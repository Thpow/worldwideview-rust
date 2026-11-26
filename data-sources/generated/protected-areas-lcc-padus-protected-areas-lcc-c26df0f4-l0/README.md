# PADUS Protected Areas LCC

WorldWideView Rust data-source package for `arcgis.c26df0f4caae.l0`.

ArcGIS FeatureServer layer 'PADUS Protected Areas LCC' from 'Protected Areas LCC'. Data layer used in the PAD-US Explorer application. This layer includes data powering the state geographic filter.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c26df0f4caae45168a3acaae9501e64c
- Service: https://services.arcgis.com/v01gqwM5QqNysAAi/arcgis/rest/services/PADUS_Protected_Areas_LCC/FeatureServer
- Layer: `PADUS Protected Areas LCC` (`esriGeometryPolygon`)
- Owner: `mcroft@usgs.gov_USGS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
