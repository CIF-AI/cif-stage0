# The learning page at learning.thexi.dev: static files on Cloudflare, open to anyone
# with the link. No server code of ours, no database, no analytics, nothing collected.

terraform {
  # State lives outside the checkout: init with
  # -backend-config="path=$HOME/.local/state/cif-learning/terraform.tfstate"
  backend "local" {}
  required_version = ">= 1.11.0"
  required_providers {
    cloudflare = { source = "cloudflare/cloudflare", version = "5.30.0" }
  }
}

variable "api_token" {
  type        = string
  sensitive   = true
  description = "Can edit Worker scripts on the account and Worker routes on thexi.dev."
}

variable "account_id" { type = string }
variable "zone_id" { type = string }

variable "hostname" {
  type    = string
  default = "learning.thexi.dev"
}

provider "cloudflare" {
  api_token = var.api_token
}

resource "cloudflare_workers_script" "site" {
  account_id         = var.account_id
  script_name        = "cif-learning"
  compatibility_date = "2026-12-01"
  main_module        = "worker.js"
  content_file       = "${path.module}/worker.js"
  content_sha256     = filesha256("${path.module}/worker.js")
  bindings           = [{ type = "assets", name = "ASSETS" }]
  assets = {
    directory = "${path.module}/../site"
    config = {
      html_handling      = "auto-trailing-slash"
      not_found_handling = "none"
      headers            = <<-EOT
        /*
          Content-Security-Policy: default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'
          X-Content-Type-Options: nosniff
          Referrer-Policy: no-referrer
          X-Robots-Tag: noindex
          Permissions-Policy: camera=(), microphone=(), geolocation=()
      EOT
    }
  }
}

resource "cloudflare_workers_custom_domain" "site" {
  account_id = var.account_id
  zone_id    = var.zone_id
  hostname   = var.hostname
  service    = cloudflare_workers_script.site.script_name
}

# One address only.
resource "cloudflare_workers_script_subdomain" "site" {
  account_id       = var.account_id
  script_name      = cloudflare_workers_script.site.script_name
  enabled          = false
  previews_enabled = false
}

output "url" { value = "https://${cloudflare_workers_custom_domain.site.hostname}" }
