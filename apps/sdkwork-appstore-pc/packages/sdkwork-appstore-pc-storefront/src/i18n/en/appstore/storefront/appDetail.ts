export const appDetail = {
  header: {
    back: 'Back',
    get: 'GET',
    share: 'Share App',
    wishlist: 'Save to wishlist',
    wishlisted: 'Remove from wishlist',
    backToStore: 'Back',
    shareApp: 'Share Application',
    inAppPurchases: 'In-App Purchases'
  },
  install: {
    forOs: 'Install for {{os}}',
    downloadForOs: 'Download for {{os}}',
    download: 'Download',
    downloading: 'Downloading...',
    choosePlatform: 'Choose platform',
    unavailableFor: 'Not available for {{os}}',
    chooseHint: 'Pick the build that matches your device.',
    moreOptions: 'More download options',
    menuTitle: 'Available builds',
    thisDevice: 'This device',
    recommended: 'Recommended',
    alsoFor: 'Also for {{platforms}}',
    emulatedHint: 'Runs in compatibility mode on this device',
    incompatibleHint: 'may not run on this device',
    incompatibleWarning: 'This build may not run on this device',
    artifactPending: 'Installer not published yet',
    archUnknown: 'Any CPU',
    openInstalled: 'Open',
    installedHint: 'Installed on this device',
    buy: 'Buy'
  },
  downloads: {
    title: 'Download installers',
    subtitle: 'Every published build, by platform and CPU architecture',
    install: 'Install',
    acquire: 'Get',
    download: 'Download',
    pending: 'Not published yet'
  },
  downloadPanel: {
    title: 'Downloads & delivery',
    subtitle: 'Get this app for PC, H5, mobile app, or mini program',
    open: 'Open link',
    copyLink: 'Copy link',
    copyShareLink: 'Copy page link',
    copied: 'Copied',
    copyFailed: 'Copy failed — copy it manually',
    pc: {
      title: 'PC version',
      description: 'Windows, macOS, and Linux installers, plus the desktop web address',
      accessLabel: 'PC access address'
    },
    h5: {
      title: 'H5 version',
      description: 'Use it in the browser, or scan to open it on a phone'
    },
    mobileApp: {
      title: 'Mobile app',
      description: 'Scan to install or open the mobile app on a phone'
    },
    miniprogram: {
      title: 'Mini program',
      description: 'Scan to open this app as a mini program',
      platformNames: {
        wechat: 'WeChat Mini Program',
        alipay: 'Alipay Mini Program',
        douyin: 'Douyin Mini Program',
        qq: 'QQ Mini Program'
      }
    }
  },
  notFound: 'App Not Found',
  goBack: 'Go Back',
  stats: {
    ratings: 'Ratings',
    age: 'Age',
    charts: 'Charts',
    developer: 'Developer',
    downloads: 'Downloads',
    ageRating: 'Age Rating',
    category: 'Category',
    yearsOld: 'Years Old'
  },
  description: {
    title: 'About this app'
  },
  whatsNew: {
    title: "What's New",
    version: 'Version {{version}}'
  },
  specEval: {
    title: 'AI Model Evaluation',
    subtitle: '{{name}} is a multi-spec evaluation app: {{model}} model and {{agent}} agent candidates, each rated and reviewed separately.',
    kind: {
      all: 'All Specs',
      model: 'Model',
      agent: 'Agent'
    },
    benchmarkLabel: 'Official benchmark',
    sampleSize: '{{count}} {{unit}} sample',
    sampleUnit: {
      votes: 'votes',
      tasks: 'tasks',
      questions: 'questions'
    },
    rankSuffix: '',
    userRatingLabel: 'User rating · {{count}} reviews',
    communityLabel: 'Community field notes',
    communityDesc: '{{count}} users have rated {{name}}. Your hands-on score helps others choose.',
    communityHint: 'Benchmark scores come from official suites; user ratings come from real usage',
    reviewsTitle: 'Reviews of {{name}}',
    writeReview: 'Rate this spec',
    formTitle: 'Rate & review {{name}}',
    commentPlaceholder: "Describe how {{name}} performed in this evaluation, its strengths and weaknesses...",
    defaultTitle: '{{name}} spec review',
    submitBtn: 'Publish Spec Review',
    loading: 'Loading spec ratings...',
    noReviews: 'No reviews for {{name}} yet. Be the first to rate it!'
  },
  reviews: {
    title: 'Ratings & Reviews',
    writeReview: 'Write a Review',
    cancelReview: 'Cancel Review',
    noReviews: 'No reviews yet. Be the first to leave a review!',
    formTitle: 'Write Your Review & Rating',
    defaultUser: 'SDKWork User',
    defaultTitle: 'Highly Recommended App',
    namePlaceholder: 'Your Nickname (Optional)',
    titlePlaceholder: 'Review Title (e.g. Smooth interface, easy to use)',
    commentPlaceholder: 'Describe your experience, suggestions, or what you liked...',
    submitSuccess: 'Submitted Successfully!',
    submitting: 'Submitting...',
    submitBtn: 'Publish Review',
    outOf: 'Out of 5.0',
    totalReviews: '{{count}} Ratings',
    userLabel: 'User: {{user}}',
    helpful: 'Helpful',
    submitReview: 'Submit Review',
    ratingLabel: 'Your Rating',
    averageRating: 'Average Rating',
    basedOn: 'Based on {{count}} ratings',
    missingAppId: 'Cannot submit review: missing app ID',
    loginRequired: 'Sign in to write a review',
    submitFailed: 'Submission failed, please try again later'
  },
  info: {
    title: 'Information',
    provider: 'Provider',
    size: 'Size',
    category: 'Category',
    language: 'Language',
    ageRating: 'Age Rating',
    compatibility: 'Compatibility'
  },
  inAppPurchases: {
    title: 'In-App Purchases'
  },
  privacy: {
    title: 'App Privacy',
    seeDetails: 'See Details',
    developerPractices: "The developer, {{developer}}, indicated that the app's privacy practices may include handling of data as described below.",
    linkedTitle: 'Data Linked to You',
    linkedDesc: 'The following data may be collected and linked to your identity:',
    notLinkedTitle: 'Data Not Linked to You',
    notLinkedDesc: 'The following data may be collected but is not linked to your identity:',
    subtitle: 'The developer has outlined privacy disclosures to ensure security and compliance.'
  },
  moreByDeveloper: {
    title: 'More by {{developer}}',
    seeAll: 'See All',
    noOtherApps: 'No other apps available from this developer.'
  },
  recommendations: {
    boardGameTitle: 'Similar Board & Card Games',
    similarTitle: 'Similar App Recommendations',
    badge: 'Smart Match',
    boardGameSubtitle: 'Recommended board & card games based on the rules of {{name}}',
    similarSubtitle: 'Accurately matched based on the features and category of {{name}}',
    hall: 'Game Hall',
    matchPercent: '{{percent}}% Match',
    playersTenThousand: '{{count}}W Players',
    playersExact: '{{count}} Players',
    open: 'Open',
    get: 'Get'
  }
};
