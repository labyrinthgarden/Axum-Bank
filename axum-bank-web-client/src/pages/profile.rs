use yew::prelude::*;

#[function_component(ProfilePage)]
pub fn profile_page() -> Html {
  html! {
    <div class="card">
      <h2>{ "Profile" }</h2>
      <h1>{ "Name" }</h1>
      <h1>{ "SSN: "}</h1>
    </div>
  }
}
