# Weak on purpose. Never build this for a real app.
FROM node
ENV API_TOKEN=practice-lab-token-1
RUN curl -fsSL https://example.com/install.sh | sh
COPY . .
CMD ["node", "server.js"]
