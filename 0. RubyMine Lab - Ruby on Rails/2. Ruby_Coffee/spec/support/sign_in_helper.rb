module SignInHelper
  def sign_in(user = create(:user))
    post session_path, params: { email_address: user.email_address, password: user.password }
  end
end
