document.addEventListener("DOMContentLoaded", () => {
    let rentalData = varStore.rentalData;
    if (typeof rentalData !== 'object') {
        rentalData = {};
    }

    /* Jquery included in navbar fix later for reliability */
    let placeholderElement = $('[tag-placeholder-rental]');
    let propertyList = rentalData['properties'] ?? [];
    propertyList.forEach((property) => {
        let newElement = placeholderElement.clone();
        newElement.removeClass('hide');

        let rentalImages = property['images'] ?? [];
        let firstImage = rentalImages[0] ?? {};
        newElement.find('[tag-rental-img]').attr('src', firstImage['imagelink'] ?? '');
        newElement.find('[tag-rental-image-count]').text(
            rentalImages.length + (rentalImages.length === 1 ? ' Photo' : ' Photos')
        );
        if (rentalImages.length === 0) {
            newElement.find('[tag-rental-image-count-container]').hide();
        }

        newElement.find('[tag-rental-price]').text('$' + (property['rent'] ?? 'N/A') + '/mo');
        newElement.find('[tag-rental-beds]').text((property['bedrooms'] ?? 'N/A') + ' Bed');
        newElement.find('[tag-rental-baths]').text((property['bathrooms'] ?? 'N/A') + ' Bath');
        newElement.find('[tag-rental-area]').text((property['sqft'] ?? 'N/A') + ' ft²');
        newElement.find('[tag-rental-address]').text(property['address'] ?? 'N/A');

        if (property['city'] && property['state']) {
            newElement.find('[tag-rental-location]').text(property['city'] + ', ' + property['state']);
        }

        property['class_ad'] = property['class_ad'] ?? 'No Description Provided!';
        property['class_ad_truncated'] = property['class_ad'] ?? 'No Description Provided!';
        if (property['class_ad'].length >= 180) {
            property['class_ad_truncated'] = property['class_ad'].slice(0, 175) + '...';
        }
        newElement.find('[tag-rental-description]').text(property['class_ad_truncated']);

        newElement.on('click', (evt) => {
            evt.preventDefault();
            window.location.hash = property['property_id'];

            $('[tag-rental-modal]').removeClass('inactive');
            $('[tag-rental-modal]').on('click', function (e) {
                if (!$(e.target).closest('[tag-rental-modal-content]').length) {
                    $(this).addClass('inactive');
                    window.location.hash = '';
                }
            });
            $('[tag-modal-apply-btn]').on('click', function (e) {
                window.location = property['app_link'].length ? property['app_link'] : '/contact';
            });

            if (property['address']) {
                let address = property['address'] + ' ' + property['city'] + ',' + property['state'];
                let baseEmbedUrl = 'https://www.google.com/maps/embed/v1/place?key=AIzaSyCu1RwjICem7MPqXQOKPdd3x8PE3ccVKcY';
                let fullEmbedUrl = baseEmbedUrl + '&q=' + encodeURIComponent(address);
                $('[tag-modal-rental-map-embed]').attr('src', fullEmbedUrl);
            }

            $('[tag-modal-rental-location]').text('Location Not Listed');
            if (property['city'] && property['state']) {
                $('[tag-modal-rental-location]').text(property['city'] + ', ' + property['state']);
            }

            $('[tag-modal-rental-image]').remove(); /* Remove Any Existing Images & Replace With New Ones */
            $('[tag-image-indicator]').remove(); /* Remove Any Existing Images & Replace With New Ones */
            let placeholderCarouselImgElement = $('[tag-modal-rental-image-placeholder]');
            let placeholderCarouselImgIndicatorElement = $('[tag-image-indicator-placeholder]');
            let rentalImages = property['images'] ?? [];
            if (rentalImages.length === 0) {
                let newImageElement = placeholderCarouselImgElement.clone();
                newImageElement.removeClass('hide');
                newImageElement.removeAttr('tag-modal-rental-image-placeholder');
                newImageElement.attr('tag-modal-rental-image', '');
                newImageElement.attr('src', 'images/realty-logo.png');
                newImageElement.css('padding', '10%');
                newImageElement.appendTo('[tag-card-container]');
            } else {
                for (let image of rentalImages) {
                    if (rentalImages.length > 1) {
                        let newIndicatorElement = placeholderCarouselImgIndicatorElement.clone();
                        newIndicatorElement.removeClass('hide');
                        newIndicatorElement.removeAttr('tag-image-indicator-placeholder');
                        newIndicatorElement.attr('tag-image-indicator', '');
                        newIndicatorElement.appendTo('[tag-image-indicator-container]');
                    }
                    let newImageElement = placeholderCarouselImgElement.clone();
                    newImageElement.removeClass('hide');
                    newImageElement.removeAttr('tag-modal-rental-image-placeholder');
                    newImageElement.attr('tag-modal-rental-image', '');
                    newImageElement.attr('tag-carousel-card', '');
                    newImageElement.attr('src', image['imagelink'] ?? '');
                    newImageElement.appendTo('[tag-card-container]');
                }
            }
            if (window.rentalCarousel) {
                window.rentalCarousel.reset();
            }

            $('[tag-modal-rental-price]').text('$' + (property['rent'] ?? 'N/A') + '/mo');
            $('[tag-modal-rental-beds]').text((property['bedrooms'] ?? 'N/A') + ' Bed');
            $('[tag-modal-rental-baths]').text((property['bathrooms'] ?? 'N/A') + ' Bath');
            $('[tag-modal-rental-area]').text((property['sqft'] ?? 'N/A') + ' ft²');
            $('[tag-modal-rental-address]').text(property['address'] ?? 'N/A');

            $('[tag-modal-rental-feature]').remove(); /* Remove Any Existing Features & Replace With New Ones */
            let placeholderRentalFeatureElement = $('[tag-modal-rental-feature-placeholder]');
            let rentalFeatures = property['features'] ?? [];
            if (rentalFeatures.length == 0) {
                $('[tag-modal-rental-features-section]').addClass('hide');
            } else {
                $('[tag-modal-rental-features-section]').removeClass('hide');
                for (let feature of rentalFeatures) {
                    let newFeatureElement = placeholderRentalFeatureElement.clone();
                    newFeatureElement.removeClass('hide');
                    newFeatureElement.removeAttr('tag-modal-rental-feature-placeholder');
                    newFeatureElement.attr('tag-modal-rental-feature', '');
                    newFeatureElement.children().text(feature);
                    newFeatureElement.appendTo('[tag-modal-rental-features-container]');
                }
            }

            property['class_ad'] = property['class_ad'] ?? 'No Description Provided!';
            $('[tag-modal-rental-description]').text(property['class_ad']);
        });

        newElement.appendTo('[tag-rentals-container]');
        if (window.location.hash === '#' + property['property_id']) {
            newElement.click();
        }
    });

    /* Carousel Code */
    jQuery.fn.carousel = function(options = {}) {
        let carousel = {};

        let reset = () => {
            //Variable Propertied
            carousel.boundary = 1; //How many cards prior to the total cards to stop scrolling and leave on screen

            //Calculated Properties
            carousel.element = $(this);
            carousel.cardContainer = carousel.element.find("[tag-card-container]");
            carousel.cards = carousel.element.find("[tag-carousel-card]");
            carousel.currentIndex = 0;
            carousel.currentPosition = 0;
            carousel.circular = options.circular ?? false;
            validateButtonVisibility();
            updatePosition('');
        }
        carousel.reset = () => { reset(); };
        reset();

        function convertToVw(width) {
            return (width / window.innerWidth) * 100;
        }

        //Carousel Functions
        //- Public Functions (Attached to element)
        //Update carousel's offset position by the amount specified with count, in the direction specified by slide
        function updatePosition(slide = "right", count = 0) {
            let offsetIndex = carousel.currentIndex;
            let positionOffset = 0;
            let rightBoundary = (carousel.cards.length - carousel.boundary);
            for (let i = 0; i < count; i++) {
                if (slide === "right") { //Slide right moves current out of view, slide left brings previous back
                    if (offsetIndex < rightBoundary) {

                        positionOffset += convertToVw(carousel.cards.eq(offsetIndex).outerWidth());
                        offsetIndex++;
                    } else {
                        offsetIndex = 0;
                        for (let x = 0; x < (carousel.cards.length - carousel.boundary); x++) {
                            positionOffset -= convertToVw(carousel.cards.eq(x).outerWidth());
                        }
                    }
                } else if (slide === "left") {
                    if (offsetIndex > 0) {
                        positionOffset -= convertToVw(carousel.cards.eq(offsetIndex-1).outerWidth());
                        offsetIndex--;
                    } else {
                        offsetIndex = (carousel.cards.length - carousel.boundary);
                        for (let x = 0; x < offsetIndex; x++) {
                            positionOffset += convertToVw(carousel.cards.eq(x).outerWidth());
                        }
                    }
                }
            }
            carousel.currentIndex = offsetIndex;
            carousel.currentPosition = carousel.currentPosition - positionOffset;
            carousel.cardContainer.css("transform", `translateX(${carousel.currentPosition}vw)`);
            validateButtonVisibility();
        }
        carousel.updatePosition = (slide = "right", count = 1) => { updatePosition(slide, count); };

        function recalcPositions() {
            let positionOffset = 0;
            for (let i = 0; i < carousel.currentIndex; i++) {
                positionOffset -= convertToVw(carousel.cards.eq(i).outerWidth());
            }
            carousel.currentPosition = positionOffset;
            carousel.cardContainer.css("transform", `translateX(${carousel.currentPosition}vw)`);
        }
        carousel.recalcPositions = () => { recalcPositions(); };

        //- Private Functions
        //Validate button visibility. Whether there is a card prior to current index (Start of carousel) or past right boundary (End of carousel)
        function validateButtonVisibility() {
            if (carousel.cards.length - carousel.boundary === 0) {
                carousel.element.find("[tag-carousel-btn-left]").hide();
                carousel.element.find("[tag-carousel-btn-right]").hide();
            } else {
                if (carousel.currentIndex <= 0 && carousel.circular !== true) {
                    carousel.element.find("[tag-carousel-btn-left]").hide();
                } else {
                    carousel.element.find("[tag-carousel-btn-left]").show();
                }
                if (carousel.currentIndex >= (carousel.cards.length - carousel.boundary) && carousel.circular !== true) {
                    carousel.element.find("[tag-carousel-btn-right]").hide();
                } else {
                    carousel.element.find("[tag-carousel-btn-right]").show();
                }
            } 
            carousel.element.find("[tag-image-indicator]").removeClass('active');
            carousel.element.find("[tag-image-indicator]").eq(carousel.currentIndex).addClass('active');
        }

        //Validate there's enough room for the cards at the set boundary level. If there isn't drop one level. (Done by checking the last n=boundary cards widths and container gaps).
        function getRequiredWidth() { //Note/TODO this works only for cards ahead of the index, if items are changed behing it'll mess with the offest
            let cardWidths = carousel.cards.slice(-carousel.boundary).map(function() { return $(this).outerWidth(); }).toArray();
            let requiredCardWidth = cardWidths.reduce((a, b) => { return a + b; }, 0);
            let requiredGapWidth = parseInt(carousel.cardContainer.css("gap")) * carousel.boundary;
            return requiredCardWidth + requiredGapWidth;
        }
        function validateWidth() {
            if (carousel.cardContainer.outerWidth() < getRequiredWidth() && carousel.boundary > 1) {
                carousel.boundary -= 1;
                carousel.element.find("[tag-carousel-btn-right]").show();
            }
        };
        setInterval(validateWidth, 300); //Validate with polling incase cards are dynamically sized cmCarousel will account for a changed cards width overflowing container

        carousel.element.find("[tag-carousel-btn-left]").click(function() {
            carousel.updatePosition("left", 1);
        });
        carousel.element.find("[tag-carousel-btn-right]").click(function() {
            carousel.updatePosition("right", 1);
        });
        window.addEventListener('resize', (event) => {
            recalcPositions();
        });
        return carousel;
    };
    window.rentalCarousel = $('[tag-carousel-container]').carousel({ circular: true });
});
