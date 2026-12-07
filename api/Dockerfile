FROM --platform=$BUILDPLATFORM maven:3.9-eclipse-temurin-21@sha256:99e61abcff91a9b1333463bd8451fb18495d6eba9250ac66a338b518f8278320 AS build
WORKDIR /build
COPY pom.xml .
RUN mvn -B -q dependency:go-offline
COPY src ./src
RUN mvn -B -q package -DskipTests

FROM eclipse-temurin:21-jre-alpine@sha256:5d7689f47d670aca766b9503a70bccc2d73b4eb9221ae8f714ae958313c4ce70
RUN apk upgrade --no-cache && addgroup -S migrador && adduser -S migrador -G migrador
WORKDIR /app
COPY --from=build --chown=migrador:migrador /build/target/quarkus-app/lib/ ./lib/
COPY --from=build --chown=migrador:migrador /build/target/quarkus-app/*.jar ./
COPY --from=build --chown=migrador:migrador /build/target/quarkus-app/app/ ./app/
COPY --from=build --chown=migrador:migrador /build/target/quarkus-app/quarkus/ ./quarkus/
USER migrador
EXPOSE 8080
ENV JAVA_OPTS="-XX:MaxRAMPercentage=75 -XX:+UseZGC -Djava.util.logging.manager=org.jboss.logmanager.LogManager"
ENTRYPOINT ["sh", "-c", "exec java $JAVA_OPTS -jar quarkus-run.jar"]
