FROM alpine:3.20
RUN apk add --no-cache bash jq
WORKDIR /app
COPY exam1-app.sh ./
RUN chmod +x exam1-app.sh
ENTRYPOINT ["/app/exam1-app.sh"]
