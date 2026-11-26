# Agricultural Locations — Agri Locations

WorldWideView Rust data-source package for `arcgis.8e5a30ffab3d.l19`.

ArcGIS FeatureServer layer 'Agri Locations' from 'Agricultural Locations'. Mapped agricultural location records with project, district, city, and country attributes for locations across parts of Africa and the Arabian Peninsula.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8e5a30ffab3d43f48971d3fdd471ab67
- Service: https://services1.arcgis.com/jz3ndhbYV5K9NwI8/arcgis/rest/services/Agri_Location/FeatureServer
- Layer: `Agri Locations` (`esriGeometryPoint`)
- Owner: `subscriptions@eliteprojects.ae`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
