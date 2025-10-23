FROM registry.gitlab.cs.ut.ee/devops/teams/vertikal-rotierender-fisch/gutefrage.ee/node:24 AS builder

WORKDIR /usr/app
RUN chown -R node:node ./
USER node

ARG BACKEND_URL
ENV VITE_BACKEND_URL=$BACKEND_URL

COPY package*.json ./
RUN npm ci
COPY --chown=node:node ./ ./

RUN npm run build

FROM registry.gitlab.cs.ut.ee/devops/teams/vertikal-rotierender-fisch/gutefrage.ee/nginx:stable-alpine AS production

COPY --from=builder /usr/app/dist /usr/share/nginx/html
COPY --from=build-stage /usr/app/nginx/default.conf /etc/nginx/conf.d/default.conf

EXPOSE 80

ENTRYPOINT ["nginx", "-g", "daemon off;"]