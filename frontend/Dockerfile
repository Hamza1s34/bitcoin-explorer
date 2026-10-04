FROM node:22-alpine
WORKDIR /app
COPY frontend/package.json frontend/package-lock.json ./
RUN npm ci --no-audit --no-fund && chown -R node:node /app
COPY --chown=node:node frontend/ ./
USER node
EXPOSE 5173
CMD ["npm", "run", "dev"]
