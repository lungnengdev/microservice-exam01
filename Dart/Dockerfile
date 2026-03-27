FROM dart:stable AS builder
WORKDIR /app
COPY pubspec.yaml ./
RUN dart pub get
COPY bin ./bin
RUN dart compile exe bin/exam1_app.dart -o exam1-app

FROM debian:bookworm-slim
WORKDIR /app
COPY --from=builder /app/exam1-app .
ENV PORT=3000
EXPOSE 3000
CMD ["./exam1-app"]
