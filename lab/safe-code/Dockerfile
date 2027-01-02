FROM node:24.11-alpine
WORKDIR /app
COPY --chown=node:node . .
RUN --mount=type=secret,id=npm_token,env=NPM_TOKEN npm ci
USER node
CMD ["node", "server.js"]
