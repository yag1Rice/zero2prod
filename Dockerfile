# Explanation of recipes (i.e., allowing for caching of building dependencies) https://chatgpt.com/share/e/6b24d49c-95ec-83e9-bf73-2ae77e6a2869
FROM lukemathwalker/cargo-chef:latest-rust-1.95.0 AS chef
# Let's switch our working directory to `app` (equivalent to `cd app`)
# The `app` folder will be created for us by Docker in case it does not
# exist already.
WORKDIR /app
# No lld/clang install needed: .cargo/config.toml only sets a custom linker
# for macOS targets, and the container builds for Linux.

FROM chef AS planner
COPY . .
# Compute a lock-like file for our project
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS builder
COPY --from=planner /app/recipe.json recipe.json
# Build our project dependencies, not our application via cargo chef cook. 
# This will cache our dependencies and speed up future builds.

RUN cargo chef cook --release --recipe-path recipe.json
# Up to this point, if our dependency tree stays the same,
# all layers should be cached.

# Copy all files from our working environment to our Docker image
COPY . .
# - First . (source): Everything inside the Docker build context, which is typically your local project directory.
# - Second . (destination): The current working directory inside the Docker image.

# set the SQLX_OFFLINE environment variable to true in our Dockerfile to force sqlx to look at the saved metadata instead of trying to query a live database
ENV SQLX_OFFLINE=true

# Let's build our binary! We'll use the release profile to make it faaaast. 
# Specifically, we want to build the zero2prod binary, which is the name of our application binary as specified in Cargo.toml
RUN cargo build --release --bin zero2prod

# Runtime stage
FROM debian:trixie-slim AS runtime

WORKDIR /app

# Install OpenSSL - it is dynamically linked by some of our dependencies
# Install ca-certificates - it is needed to verify TLS certificates
# when establishing HTTPS connections
RUN apt-get update -y \
    && apt-get install -y --no-install-recommends openssl ca-certificates \
    # Clean up
    && apt-get autoremove -y \
    && apt-get clean -y \
    && rm -rf /var/lib/apt/lists/*

# Copy the compiled binary from the builder environment to our runtime environment
COPY --from=builder /app/target/release/zero2prod zero2prod

# We need the configuration files at runtime from our local machine to our Docker image
COPY configuration configuration

# Set the APP_ENVIRONMENT environment variable to production in our Dockerfile to ensure that our application runs using production.yaml config when deployed inside a Docker container.
ENV APP_ENVIRONMENT=production
# When `docker run` is executed, launch the binary!
ENTRYPOINT ["./zero2prod"]

# docker build --tag zero2prod --file Dockerfile .

# docker build	Builds a Docker image.
# --tag zero2prod	Names the resulting image zero2prod.
# --file Dockerfile	Specifies which Dockerfile to use.
# .	Uses the current directory as the build context.

# The build context is the set of files and directories that Docker can access during the build process.

# docker run --network=host zero2prod
# 1. The application shares the host's network because of --network=host.
# 2. The application connects to localhost:5432.
# 3. Docker forwards traffic from the host's port 5432 to the PostgreSQL container's port 5432.
# 4. PostgreSQL receives the connection.

# Docker does the following:
# 1. Builds the builder stage.
# 2. Encounters the second FROM and starts a new, independent stage.
# 3. Copies the compiled binary from the builder stage.
# 4. Reaches the end of the Dockerfile and exports only the last/final stage as the zero2prod image.