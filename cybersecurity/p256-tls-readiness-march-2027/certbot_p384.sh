# certbot_p384.sh - move a Let's Encrypt certificate to a P-384 key
# (Let's Encrypt's own CA chain already uses P-384, so this hardens
#  YOUR key: Chrome allows P-256 leaf keys for now, but may not later.)
certbot certificates                    # shows "Key Type" per cert

sudo certbot certonly --cert-name example.com -d example.com \
  --key-type ecdsa --elliptic-curve secp384r1 \
  --force-renewal                       # one-time reissue with new key

# Make P-384 the default for every future certificate
echo "key-type = ecdsa"           | sudo tee -a /etc/letsencrypt/cli.ini
echo "elliptic-curve = secp384r1" | sudo tee -a /etc/letsencrypt/cli.ini

# Verify: the key line should say "384 bit" / NIST CURVE: P-384
openssl x509 -in /etc/letsencrypt/live/example.com/cert.pem \
  -noout -text | grep -A2 "Public Key Algorithm"
sudo systemctl reload nginx             # or apache2 / caddy
