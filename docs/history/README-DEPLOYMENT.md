> **Historical (Dec 2026): this describes deploying the Java/Spring Boot web API, which was dropped when CLIQ moved to a single Rust binary (ADR-047 to ADR-049 in `my-maven-project/rust/DECISIONS.md`). The website now only hosts static pages and the WebAssembly playground (`editors/playground`).**

# Deployment Guide: Cloudflare Pages (Website) + Google Cloud Run (Spring Boot API)

This document describes a low-cost, low-ops deployment setup for this project:
- Website (static): Cloudflare Pages
- API (Spring Boot, Java 17): Google Cloud Run (scale-to-zero)

It includes prerequisites, step-by-step deployment, costs for your expected usage (≈300 requests/day at ~5s each), scalability options, and production hardening tips.

---

## TL;DR (Summary)
- Host /website on Cloudflare Pages (free, global CDN, HTTPS).
- Deploy /my-maven-project to Cloud Run in a free-tier region, with min-instances=0.
- Use either:
  - Direct calls from website → https://api.yourdomain.com (configure CORS), or
  - Same-origin proxy via a Cloudflare Worker/Pages Function on /api/* (no CORS issues).
- Cost at your traffic: ≈ $0/month (likely fully covered by free tiers).

---

## Repository structure (assumed)
- Website (static): /website
- API (Spring Boot): /my-maven-project

You can keep this mono-repo (Cloudflare Pages supports subdirectory builds) or split into two repos. Both approaches work.

---

## Prerequisites
- A domain you control (optional but recommended)
- Cloudflare account (Pages + DNS)
- Google Cloud account with a project and billing enabled
- Local tools (optional for CLI deploys):
  - gcloud CLI (Google Cloud SDK)
  - Docker (optional, for manual container builds)
  - Java 17 and Maven (already used by the project)

---

## Part A — Website on Cloudflare Pages (free)
Cloudflare Pages serves static sites from a Git repo with global CDN and HTTPS. Two ways to deploy:

### A1) Connect your Git repository (recommended)
1) Push this repo to GitHub/GitLab.
2) Cloudflare Dashboard → Pages → Create a project → Connect to your repo.
3) Build settings:
   - Framework preset: None
   - Build command: (leave empty)
   - Build output directory: website
   - Root directory: repository root (so Pages will publish the website/ directory)
4) Deploy → Pages will issue a preview URL and production URL.
5) Add a custom domain (e.g., https://yourdomain.com) on Pages → Cloudflare will guide you to add/verify DNS records.

### A2) Direct upload (no Git)
- Build locally if needed, then upload the contents of /website to Pages manually.
- This is fine for quick demos, but connecting Git gives you automatic deploys on push.

---

## Part B — API on Google Cloud Run (scale-to-zero)
Cloud Run runs your containerized Spring Boot app with autoscaling down to zero when idle. Two ways to build/deploy:

### B1) Deploy from source (no Dockerfile needed)
Cloud Run can build a container from your Maven project using buildpacks.

1) From your machine, authenticate and set project/region:
   ```bash
   gcloud auth login
   gcloud config set project {{GCP_PROJECT_ID}}
   gcloud config set run/region {{GCP_REGION}}   # e.g., us-central1
   ```
2) Enable services:
   ```bash
   gcloud services enable run.googleapis.com cloudbuild.googleapis.com artifactregistry.googleapis.com
   ```
3) Deploy from source (run this inside /my-maven-project):
   ```bash
   cd my-maven-project
   gcloud run deploy cliq-api \
     --source . \
     --allow-unauthenticated \
     --memory 512Mi \
     --cpu 1 \
     --concurrency 1 \
     --max-instances 3
   ```
   - concurrency=1 avoids running multiple heavy requests on the same instance (tune later)
   - memory 512Mi is usually fine for lightweight Spring Boot; increase if needed
4) Note the service URL (e.g., https://cliq-api-xxxx-uc.a.run.app). It’s public and HTTPS by default.

### B2) Deploy using a Dockerfile (manual container build)
If you prefer explicit control over the runtime image.

1) Create a Dockerfile in /my-maven-project:
   ```Dockerfile
   # Build stage
   FROM maven:3.9-eclipse-temurin-17 AS build
   WORKDIR /workspace
   COPY pom.xml .
   COPY src ./src
   RUN mvn -q -DskipTests package

   # Runtime stage
   FROM eclipse-temurin:17-jre
   WORKDIR /app
   COPY --from=build /workspace/target/*.jar app.jar
   # Tweak memory flags if needed
   ENV JAVA_OPTS="-Xms256m -Xmx384m"
   EXPOSE 8080
   CMD ["sh", "-c", "java $JAVA_OPTS -jar app.jar"]
   ```
2) Build & deploy with Cloud Build + Cloud Run (Artifact Registry optional):
   ```bash
   gcloud auth login
   gcloud config set project {{GCP_PROJECT_ID}}
   gcloud config set run/region {{GCP_REGION}}

   # Build container image in Cloud Build and store in Artifact Registry (auto-created if needed)
   gcloud builds submit --tag {{REGION}}-docker.pkg.dev/{{GCP_PROJECT_ID}}/cliq-registry/cliq-api:latest

   # Deploy to Cloud Run
   gcloud run deploy cliq-api \
     --image {{REGION}}-docker.pkg.dev/{{GCP_PROJECT_ID}}/cliq-registry/cliq-api:latest \
     --allow-unauthenticated \
     --memory 512Mi \
     --cpu 1 \
     --concurrency 1 \
     --max-instances 3
   ```

---

## Domain setup for the API (api.yourdomain.com)
Create a friendly API hostname and keep HTTPS automatic.

1) Verify your domain in Google Cloud (only once per domain):
   - Cloud Console → Cloud Run → Domain mappings → Manage domains → Verify a new domain.
2) Map domain to your service:
   ```bash
   gcloud run domain-mappings create \
     --service cliq-api \
     --domain api.yourdomain.com
   ```
3) Add the DNS records Cloud Run prints to your Cloudflare DNS (CNAME or A/AAAA records). Wait for propagation.
4) Cloud Run will automatically provision an SSL certificate for api.yourdomain.com.

---

## Connect website → API
Pick ONE of the patterns below.

### Option 1: Separate origins (simpler; needs CORS)
- Website: https://yourdomain.com (Cloudflare Pages)
- API: https://api.yourdomain.com (Cloud Run)

Update the Spring Boot CORS in production to allow only your website origin. Replace the development wildcard with your domain (example code):

```java
// Example: restrict to your website origin in production
// Allowed origin should be exactly your Pages domain, e.g., https://yourdomain.com
// Do not keep "*" in production.

// In a @Configuration class (or update your existing CorsFilter bean)
@Bean
public CorsFilter corsFilter() {
    CorsConfiguration cors = new CorsConfiguration();
    cors.setAllowCredentials(false);
    cors.setAllowedOrigins(java.util.List.of("https://yourdomain.com"));
    cors.addAllowedHeader("*");
    cors.addAllowedMethod("*");

    UrlBasedCorsConfigurationSource source = new UrlBasedCorsConfigurationSource();
    source.registerCorsConfiguration("/**", cors);
    return new CorsFilter(source);
}
```

Then configure your frontend to call https://api.yourdomain.com/api/execute and /api/health.

### Option 2: Same-origin via Cloudflare Worker/Pages Function (no CORS)
Proxy /api/* from your website domain to Cloud Run.

Worker example (TypeScript/JavaScript):
```js
// Route this worker on your domain at /api/*
// e.g., Pages → Functions or Workers → Routes: yourdomain.com/api/*
const API_ORIGIN = 'https://cliq-api-xxxx-uc.a.run.app'; // or https://api.yourdomain.com

export default {
  async fetch(request) {
    const url = new URL(request.url);
    if (url.pathname.startsWith('/api/')) {
      const upstream = new URL(API_ORIGIN);
      // forward path after /api
      upstream.pathname = url.pathname.replace(/^\/api/, '');
      upstream.search = url.search;
      return fetch(new Request(upstream, request));
    }
    return new Response('Not found', { status: 404 });
  }
};
```
- Pros: frontend calls /api/... on the same domain (no CORS config needed)
- Keep secrets out of Workers; only proxy traffic.

---

## Cost estimate (your usage: ~300 requests/day × 5s)
- Cloudflare Pages: $0 (free tier)
- Cloud Run (scale-to-zero):
  - vCPU-seconds: ~45,000 × ~$0.000024 ≈ $1.08
  - Memory (0.5 GiB): ~45,000 × ~$0.0000025 ≈ $0.06
  - Requests: 9,000 × ~$0.40/M ≈ $0.004
  - Total pre free-tier: ≈ $1.15/month
  - Free tier in eligible regions typically covers all of this → effectively $0/month
- Domain: registrar cost only (Cloudflare DNS is free)

Notes:
- Cold starts: With min-instances=0, expect a short delay on the first request after idle. If you want to keep 1 warm instance, set `--min-instances 1` (incurs idle memory charges; still usually low, but no longer zero-cost when idle).

---

## Scalability and tuning
- Concurrency: Start with `--concurrency 1` for CPU-heavy or long-running requests (your average 5s). Increase to 2–4 only if the CPU and memory can comfortably handle multiple concurrent requests.
- Max instances: `--max-instances 3` caps surge; raise if you expect spikes.
- Memory: 512Mi is a starting point. Increase to 1Gi if you see OOM or GC pressure.
- Region: choose a nearby free-tier region to minimize latency and keep free-tier eligibility.

---

## Production hardening checklist
- Security
  - Restrict CORS to your website origin (if using separate origins).
  - Add rate limiting: Cloudflare WAF rules (free/low cost) or Cloud Run + Cloud Armor if needed.
  - Validate request payload sizes and enforce a server-side timeout.
- Reliability
  - Health endpoint (/api/health) already available; configure Cloud Run health checks.
  - Logging: use Cloud Run Logs (Cloud Logging) and Cloudflare analytics.
- Config/Secrets
  - Use environment variables (Cloud Run → Variables & Secrets) for any sensitive config.
  - Do not expose secrets in the frontend or Workers.
- CI/CD
  - Cloudflare Pages auto-deploys on git push.
  - For Cloud Run, add a GitHub Action to build & deploy on changes to /my-maven-project.

Example GitHub Action (Cloud Run from source):
```yaml
name: Deploy API to Cloud Run
on:
  push:
    paths:
      - 'my-maven-project/**'
    branches: [ main ]

jobs:
  deploy:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: google-github-actions/auth@v2
        with:
          credentials_json: ${{ secrets.GCP_CREDENTIALS }}
      - uses: google-github-actions/setup-gcloud@v2
        with:
          project_id: ${{ secrets.GCP_PROJECT_ID }}
      - name: Deploy to Cloud Run
        working-directory: my-maven-project
        run: |
          gcloud run deploy cliq-api \
            --source . \
            --allow-unauthenticated \
            --region ${{ secrets.GCP_REGION }} \
            --memory 512Mi --cpu 1 --concurrency 1 --max-instances 3
```

---

## Testing
- API health:
  ```bash
  curl -s https://api.yourdomain.com/api/health
  ```
- Execute sample code:
  ```bash
  curl -s -X POST https://api.yourdomain.com/api/execute \
    -H 'Content-Type: application/json' \
    -d '{"code":"H [] [0]\nMEASURE [0]"}'
  ```
- Website: open your Cloudflare Pages production URL (or your custom domain).

---

## When to revisit the architecture
- If traffic becomes steady 24/7 or latency-sensitive, a small VPS (Nginx + Spring Boot) can be cheaper than serverless, but adds ops overhead.
- If cold starts are a concern, set `--min-instances 1` (small cost) or move to a lighter runtime/framework.
- If you need advanced networking, VPC access, or multi-service composition, consider Terraform/IaC and possibly GKE (Kubernetes) later.

---

## FAQ
- Q: Do I need to change my current code?
  - A: Not to deploy. For production, restrict CORS to your website domain (remove the wildcard), and consider request timeouts and rate limiting.
- Q: Where do I put the API base URL in the website?
  - A: Either call https://api.yourdomain.com directly (set CORS), or proxy /api/* with a Cloudflare Worker to keep the same origin.
- Q: Can I keep everything $0?
  - A: Yes, at your current usage, Cloudflare Pages + Cloud Run (free-tier region, scale-to-zero) should remain within free tiers.

---

Happy deploying!
