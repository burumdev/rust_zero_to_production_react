export type AdminLoginRequest = {
  username: string;
  password: string;
};

export type AdminChangePasswordRequest = {
  current_password: string;
  new_password: string;
  new_password_check: string;
};

export type AdminPublishNewsletterRequest = {
  title: string;
  content: string;
};

export type PublishedNewsletter = {
  title: string;
  content: string;
  published_at: string;
  sent_at: string | null;
  admin_username: string;
};

export type PublishedNewslettersResponse = {
  newsletters: PublishedNewsletter[];
};
