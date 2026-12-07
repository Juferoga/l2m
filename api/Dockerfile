FROM --platform=$BUILDPLATFORM maven:3.10.0-eclipse-temurin-27 AS build
WORKDIR /build
COPY pom.xml .
RUN mvn -B -q dependency:go-offline
COPY src ./src
RUN mvn -B -q package -DskipTests

FROM eclipse-temurin:21-jre-alpine
RUN addgroup -S migrador && adduser -S migrador -G migrador
WORKDIR /app
COPY --from=build --chown=migrador:migrador /build/target/quarkus-app/lib/ ./lib/
COPY --from=build --chown=migrador:migrador /build/target/quarkus-app/*.jar ./
COPY --from=build --chown=migrador:migrador /build/target/quarkus-app/app/ ./app/
COPY --from=build --chown=migrador:migrador /build/target/quarkus-app/quarkus/ ./quarkus/
USER migrador
EXPOSE 8080
ENV JAVA_OPTS="-XX:MaxRAMPercentage=75 -XX:+UseZGC -Djava.util.logging.manager=org.jboss.logmanager.LogManager"
ENTRYPOINT ["sh", "-c", "exec java $JAVA_OPTS -jar quarkus-run.jar"]
