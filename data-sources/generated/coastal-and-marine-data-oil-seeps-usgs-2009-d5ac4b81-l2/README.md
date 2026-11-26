# Coastal and Marine Data — Oil Seeps (USGS 2009)

WorldWideView Rust data-source package for `arcgis.d5ac4b816ec0.l2`.

ArcGIS FeatureServer layer 'Oil Seeps (USGS 2009)' from 'Coastal and Marine Data'. Marine data in the region surrounding the Dangermond Preserve, Santa Barbara (and adjacent) county.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d5ac4b816ec0466aabb04b2f5f53c87c
- Service: https://services.arcgis.com/F7DSX1DSNSiWmOqh/arcgis/rest/services/Coastal_and_Marine/FeatureServer
- Layer: `Oil Seeps (USGS 2009)` (`esriGeometryPoint`)
- Owner: `dangermond_preserve@tnc.org_TNC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
