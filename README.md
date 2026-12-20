![RV](https://raw.githubusercontent.com/TKOaly/rv-management-frontend/main/public/rv-icon.png)

# Ruokavälitys-backend

[![.github/workflows/ci.yml](https://github.com/TKOaly/rv-rust-backend/actions/workflows/node.yml/badge.svg?branch=main)](https://github.com/TKOaly/rv-backend/actions/workflows/ci.yml)

Backend for TKO-äly Ruokavälitys (Snack kiosk) written with blazing fast rust

#### Serves the following frontends:

-   [rv-rust-frontend](https://github.com/TKOaly/rv-rust-frontend) 
-   [rv-simple-web](https://github.com/TKOaly/rv-simple-web) 

## Table Of Contents

-   [Prerequisites](#prerequisites)
-   [Docker Setup](#docker-setup)
-   [Local Setup](#local-setup-without-docker)
-   [Configuration](#configuration)
-   [API](#api)

## Prerequisites

<sub>Expand sections for more info</sub>

<details>
<summary>Install Rust</summary>

  - The easiest way to install Rust and manage toolchains is with [rustup](https://rustup.rs/), Rust’s official installer and toolchain manager.

</details>
<details>
<summary>Install Docker</summary>
  
  - Follow Docker’s [official installation guide](https://docs.docker.com/engine/install/) for your operating system.
  - Add your user to the `docker` group to run Docker commands without `sudo`.    
    - may require a restart
  - Install [Docker Compose](https://docs.docker.com/compose/install/) if it isn’t included with your Docker setup.

</details>
<details open>
<summary> Install IDE plugins  </summary>

-   Recommended
    -   rust-analyzer
-   Useful
    -   an OpenAPI spec viewer
</details>
</br>

Installation instructions apply for running the project backend. To run the frontends check the respective frontend repositories [listed above](#serves-the-following-frontends) for instructions.

## Setup

### installation

```bash
git clone git@github.com:TKOaly/rv-rust-backend.git
cd rv-rust-backend
cp .env.example .env
docker-compose up -d --build app
```

By default, the server will listen on port 4040. See [Configuration](#configuration) for more.

To shutdown the environment run `docker-compose down`. The database image uses a persistent volume so data will persist across service restarts.



### Testing

```bash
docker-compose up -d db
cargo test
```

## Configuration
You can use a custom [.env](.env) file to override the environment variables set by the docker-compose file.
| Environment Variable                          | Description                                                                                                                                                                         |
| --------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| POSTGRES_USER, POSTGRES_PASSWORD, POSTGRES_DB | Postgres database configuration                                                                                                                                                     |
| JWT_SECRET                 | Secret keys for signing JWT tokens. **Do not** use default values in production! The security of authentication will depend on this key being kept secret, so treat it accordingly. |
| JWT_EXPARY                 | Time in seconds when jwt token expires   |
| HOST                                          | Host the backend is server at  |
| PORT                                          | Port the backend is served at |
| SMTP_HOST                                          | Host where smtp messages are send to |
| SMTP_PORT                                          | Port where smtp messages are send to |
| RV_TERMINAL_SECRET | Secret for protecting access to endpoints from rv terminal  **Do not** use default values in production! |
| RFID_SALT | Salt for rfid must be hexadecimal. **Do not** use default values in production! |
| ENVIRONMENT | Environment for running code `Production` or `Development` |

## API

### Authentication

The service uses [JWT tokens](https://jwt.io) for authenticating HTTP requests. All authenticated endpoints require that you include your JWT token in the request headers. The token should be included in the `Authorization` header, e.g. `Authorization: Bearer <JWT token here>`.

<!-- ### Endpoints

A full list of API endpoints and their documentation can be found at
[Swagger](https://app.swaggerhub.com/apis-docs/TKOaly/Ruokavalitys/1.1#/).
This documentation is created from an OpenAPI description of the API,
which can be found from the file `openapi.yaml`. The OpenApi spec is also used for request validation with middleware -->
