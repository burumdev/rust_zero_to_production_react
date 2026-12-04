import type { PublishedNewsletter } from '@admin/admin_types';
import { useAdminPublishedNewsletters } from '@admin/hooks/use_admin';
import { isoDatetimeToLocaleString } from '@utils/formatters';
import React from 'react';

interface NewsletterRowProps {
  newsletter: PublishedNewsletter;
  isDark: boolean;
}

const NewsletterRow: React.FC<NewsletterRowProps> = ({
  newsletter,
  isDark = false,
}) => {
  return (
    <div
      className={`table-row${isDark ? ' bg-table-dark' : ' bg-table-light'}`}
    >
      <div className="table-cell p-4">{newsletter.title}</div>
      <div className="table-cell p-4">{newsletter.content}</div>
      <div className="table-cell p-4">
        {isoDatetimeToLocaleString(newsletter.published_at)}
      </div>
      <div className="table-cell p-4">{newsletter.admin_username}</div>
      <div className="table-cell p-4">
        {isoDatetimeToLocaleString(newsletter.sent_at)}
      </div>
    </div>
  );
};

const PublishedNewsletters: React.FC = () => {
  const {
    data: newslettersData,
    isFetching,
    isSuccess,
  } = useAdminPublishedNewsletters();

  return (
    <div className="p-4">
      <h1>Published Newsletters</h1>
      {isFetching && <p>Loading...</p>}
      {isSuccess && newslettersData && (
        <div className="mt-4 table text-xs w-full">
          <div className="table-header-group font-bold">
            <div className="table-row">
              <div className="table-cell p-4 border-b-2">Title</div>
              <div className="table-cell p-4 border-b-2">Content</div>
              <div className="table-cell p-4 border-b-2">Published At</div>
              <div className="table-cell p-4 border-b-2">Published By</div>
              <div className="table-cell p-4 border-b-2">Sent At</div>
            </div>
          </div>

          {newslettersData.newsletters.map((nl, index) => {
            return (
              <div className="table-header-group">
                <NewsletterRow
                  key={`published-newsletter-${index}`}
                  newsletter={nl}
                  isDark={index % 2 > 0}
                />
              </div>
            );
          })}
        </div>
      )}
    </div>
  );
};

export default PublishedNewsletters;
