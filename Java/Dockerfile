FROM maven:3.9-eclipse-temurin-17 AS builder
WORKDIR /app
COPY pom.xml .
COPY src ./src
RUN mvn -q -DskipTests package

FROM eclipse-temurin:17-jre-jammy
WORKDIR /app
COPY --from=builder /app/target/exam1-app-0.1.0.jar ./app.jar
COPY --from=builder /app/target/lib ./lib
ENV PORT=3000
EXPOSE 3000
CMD ["sh", "-c", "exec java -cp app.jar:lib/* com.exam1.App"]
