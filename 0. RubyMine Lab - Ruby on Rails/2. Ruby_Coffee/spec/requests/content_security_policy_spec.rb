require "rails_helper"

RSpec.describe "Content security policy", type: :request do
  it "allows only the app's own files and marks the inline import map" do
    get new_session_path

    policy = response.headers["Content-Security-Policy"]
    nonce = policy[/script-src 'self' 'nonce-([^']+)'/, 1]

    expect(policy).to include("default-src 'self'", "object-src 'none'", "frame-ancestors 'none'")
    expect(response.body).to match(/<script type="importmap"[^>]*nonce="#{Regexp.escape(nonce)}"/)
  end
end
