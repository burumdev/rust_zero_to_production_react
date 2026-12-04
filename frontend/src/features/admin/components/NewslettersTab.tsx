import PublishedNewsletters from './PublishedNewsletters';
import PublishNewsletter from './PublishNewsletter';

const NewslettersTab = () => {
  return (
    <div className="w-full h-full mt-4 px-4">
      <div className="w-full h-full step-box bg-darkgray flex flex-col">
        <PublishNewsletter />
        <PublishedNewsletters />
      </div>
    </div>
  );
};

export default NewslettersTab;
