FROM node:24-alpine AS Builder

WORKDIR /usr/src/app
RUN chown node:node ./
USER node

COPY package*.json ./
RUN npm ci
COPY . .

RUN npm run build
