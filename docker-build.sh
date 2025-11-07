# build and archive container to upload over ftp if avoiding dockerhub
docker build . -t palsbot:latest
docker save palsbot:latest -o container.tar