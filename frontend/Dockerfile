FROM node:24-alpine AS builder

WORKDIR /usr/app
RUN chown -R node:node ./
USER node

COPY package*.json ./
RUN npm ci
COPY --chown=node:node ./ ./

RUN npm run build

FROM nginx:stable-alpine AS production

COPY --from=builder /usr/app/dist /usr/share/nginx/html

EXPOSE 5173

ENTRYPOINT ["nginx", "-g", "daemon off;"]