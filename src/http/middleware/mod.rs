mod analytics;
mod contribution;
mod discovery;
pub use analytics::authenticate_analytics;
pub use contribution::{ContributionKey, check_contribution};
pub use discovery::load_lookup;
mod handle_inertia_requests;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use handle_inertia_requests::HandleInertiaRequests;

#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
}
