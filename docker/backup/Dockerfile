# Runs the nightly backup. Includes a Postgres server so every backup is restored as a test.
FROM postgres:18-alpine
RUN apk add --no-cache rclone
COPY backup.sh /usr/local/bin/backup
USER postgres
ENTRYPOINT ["/usr/local/bin/backup"]
