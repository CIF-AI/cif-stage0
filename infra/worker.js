// Plain files only. This exists because the Terraform resource needs a script.
export default { fetch: (request, env) => env.ASSETS.fetch(request) };
