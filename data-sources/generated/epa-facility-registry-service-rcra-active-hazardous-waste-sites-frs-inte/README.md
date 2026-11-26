# EPA Facility Registry Service - RCRA Active Hazardous Waste Sites — FRS Interests RCRA Active

WorldWideView Rust data-source package for `arcgis.e79a61851770.l0`.

ArcGIS FeatureServer layer 'FRS_INTERESTS_RCRA_ACTIVE' from 'EPA Facility Registry Service - RCRA Active Hazardous Waste Sites'. National dataset of active hazardous waste facilities regulated under EPA's Resource Conservation and Recovery Act (RCRA), providing location and regulatory information in the United States of America and Territories.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e79a618517704831ad2ef4f61987dabf
- Service: https://services.arcgis.com/cJ9YHowT8TU7DUyn/arcgis/rest/services/FRS_INTERESTS_RCRA_ACTIVE/FeatureServer
- Layer: `FRS_INTERESTS_RCRA_ACTIVE` (`esriGeometryPoint`)
- Owner: `EPA_GEO`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
