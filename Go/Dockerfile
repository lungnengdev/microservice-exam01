FROM golang:1.22-bookworm AS builder
WORKDIR /app
COPY go.mod go.sum ./
COPY main.go ./
RUN CGO_ENABLED=0 go build -o exam1-app .

FROM debian:bookworm-slim
WORKDIR /app
COPY --from=builder /app/exam1-app .
ENV PORT=3000
EXPOSE 3000
CMD ["./exam1-app"]
