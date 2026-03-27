FROM composer:2 AS deps
WORKDIR /app
COPY composer.json ./
RUN composer install --no-dev --no-interaction --optimize-autoloader

FROM php:8.3-cli-bookworm
WORKDIR /app
COPY --from=deps /app/vendor ./vendor
COPY server.php ./
ENV PORT=3000
EXPOSE 3000
CMD ["php", "server.php"]
