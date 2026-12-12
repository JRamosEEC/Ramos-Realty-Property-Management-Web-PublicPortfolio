<div align="center">
    <img src="./src/public/images/banner-logo.jpg" alt="Ramos Realty Property Management Logo" width="75%" style="border-radius: 10px;">
</div>

# Ramos Realty Property Management – Website & Web Application

### Project By : Justin D. Ramos

### Project Link : https://www.ramosrealtypropertymanagement.com

This is a production-grade web application developed for **Ramos Realty Property Management LLC**. The project is actively maintained and continues to receive regular updates, feature enhancements, and improvements.

The application is built using **Rust (Axum)** with a MySQL database and Handlebars templating, providing a performant backend and dynamic content delivery. The frontend incorporates custom JavaScript and responsive styling to deliver an interactive user experience.

## Key Features & Integrations

- **Custom Content Management & Translation System:** An authenticated, dedicated subdomain ([translation.ramosrealtypropertymanagement.com](https://translation.ramosrealtypropertymanagement.com)) providing an on-page content tagging, editing, and translation interface. This system uses a database-driven translation structure to support dynamic content updates without requiring changes to the underlying application.
- **Search Engine Optimization (SEO):** Significant improvements to technical and on-page SEO, including structured metadata, optimized page titles and descriptions, semantic HTML, and search-engine-friendly URLs. Additional optimizations focus on page performance, responsive design, crawlability, and search engine accessibility to improve organic search visibility.
- **Rentec Integration:** Dynamically retrieves and displays available rental properties, including property details, pricing, images, and availability information.
- **Google Maps Integration:** Displays rental property locations through interactive map embeds.
- **Interactive Property Listings:** Custom property cards, detailed property modals, image carousels, property features, and application links, with support for direct linking to individual listings.
- **Contact & Inquiry System:** Backend-processed contact submissions with automated validation and spam-prevention mechanisms.
- **Containerized Deployment:** Multi-stage Docker builds, optimized production images, and Nginx reverse proxy configuration for application delivery and subdomain routing.

## Technology Stack

- **Backend:** Rust, Axum
- **Database:** MySQL, SQLx
- **External Integrations:** Rentec, Google Maps API
- **Templating:** Handlebars
- **Frontend:** Vanilla JavaScript, JQuery (Limited), HTML, CSS
- **Infrastructure:** AWS, RDS, IAM, ECS, EC2 (Linux - Entire Portfolio Run By A t2.nano), Docker, Nginx
- **Networking:** Route53 Name Servers & Nginx Acting As A Reverse Proxy, TLS/SSL certificates (Let's Encrypt W/ Automated Renewal)

## AWS Cloud Design Diagram
<div align="center">
    <img src="./src/public/images/Ramos_Portfolio_Cloud_Diagram.drawio.png">
</div>
