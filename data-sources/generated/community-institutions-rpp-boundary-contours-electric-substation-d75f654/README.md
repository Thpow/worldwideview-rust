# Community Institutions; RPP Boundary; Contours — Electric Substation

WorldWideView Rust data-source package for `arcgis.d75f65474f99.l0`.

ArcGIS FeatureServer layer 'Electric Substation' from 'Community Institutions; RPP Boundary; Contours'. Feature layer that contains multiple datasets: Community institutions; Modeled RPP boundary; Contours. Data sources for community institutions comes from the Homeland Infrastructure Foundation Level data. RPP Boundary developed by CCRCD / ACRCD. Contour data developed from USGS outputs

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d75f65474f994d0ab0a25a357d1ac3e7
- Service: https://services9.arcgis.com/rQvDDp7SSwA0WG12/arcgis/rest/services/Re_Upload/FeatureServer
- Layer: `Electric Substation` (`esriGeometryPoint`)
- Owner: `benweise`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
