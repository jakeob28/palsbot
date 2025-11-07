# sets up docker container so you can run on server
# copy the container archive and config onto the server, then run this script. The container can be started with `docker start palsbot`.
docker load -i container.tar
docker create --name palsbot \
	--env DISCORD_TOKEN='CHANGEME' \
	--env RUST_LOG='palsbot=WARN' \
	--restart unless-stopped \
	palsbot:latest
docker cp config.json5 palsbot:/app
docker start palsbot