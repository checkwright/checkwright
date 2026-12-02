# syntax=docker/dockerfile:1
FROM --platform=linux/amd64 golang:1.22@sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef AS build
RUN go build ./...

FROM build AS test
RUN go test ./...

FROM scratch
COPY --from=build /out /out
