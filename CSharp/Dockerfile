FROM mcr.microsoft.com/dotnet/sdk:8.0-bookworm-slim AS builder
WORKDIR /app
COPY exam1-app.csproj Program.cs ./
RUN dotnet restore && dotnet publish -c Release -o /out

FROM mcr.microsoft.com/dotnet/aspnet:8.0-bookworm-slim
WORKDIR /app
COPY --from=builder /out/ ./
ENV PORT=3000
EXPOSE 3000
ENTRYPOINT ["dotnet", "exam1-app.dll"]
