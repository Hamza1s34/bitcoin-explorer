FROM node:22-alpine
WORKDIR /app
COPY frontend/package.json frontend/package-lock.json ./
RUN npm ci --no-audit --no-fund && chown -R node:node /app
COPY --chown=node:node frontend/ ./
COPY --chown=node:node backend/tools-core/catalog.json /backend/tools-core/catalog.json
USER node
EXPOSE 5173
CMD ["npm", "run", "dev"]
