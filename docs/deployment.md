# Deployment

Reference setup for **qbitcoin.live**: Docker Engine/Compose v2, Nginx and Certbot on Linux. Use your own domain, paths and DNS for a fork.

## Configure

Copy `.env.example` to `.env`, set a strong `POSTGRES_PASSWORD` and restrict permissions:

```sh
cp .env.example .env
chmod 600 .env
```

Keep the password consistent with the existing database volume. Point the domain's A record to your server and `www` to the domain. Allow TCP 80/443; publish IPv6 only after verifying it.

## Start and install

Build the static site using the [development guide](development.md), then:

```sh
sudo docker compose -f compose.production.yaml up -d --build
sudo install -d /var/www/qbitcoin.live /var/www/letsencrypt
sudo cp -a frontend/dist/. /var/www/qbitcoin.live/
sudo install -m 644 nginx.bootstrap.conf /etc/nginx/sites-available/qbitcoin.live
sudo ln -sfn /etc/nginx/sites-available/qbitcoin.live /etc/nginx/sites-enabled/qbitcoin.live
sudo nginx -t
sudo systemctl reload nginx
```

## Enable HTTPS

After both domain names resolve, replace `YOUR_EMAIL` and run:

```sh
sudo certbot certonly --webroot -w /var/www/letsencrypt -d qbitcoin.live -d www.qbitcoin.live --email YOUR_EMAIL --agree-tos --non-interactive
sudo install -m 644 nginx.production.conf /etc/nginx/sites-available/qbitcoin.live
sudo nginx -t
sudo systemctl reload nginx
sudo certbot renew --dry-run
curl --fail https://qbitcoin.live/api/v1/ready
```

Reload Nginx after certificate renewal. If using Cloudflare, use **Full (strict)** after installing the origin certificate and forward the ACME challenge.

## Updates and limits

- Rebuild the API and copy the new static build using the commands above.
- PostgreSQL is persistent; Redis is an ephemeral cache.
- Only API port 3000 is published, on loopback. Nginx handles public traffic.
- Assets use a one-hour cache; explorer query URLs get `noindex, follow`.
- Forwarded client IP headers are not trusted. Proxied users share a peer quota; review edge rate limiting for your hosting setup.
- Liveness: `/api/v1/health`; dependency readiness: `/api/v1/ready`.
