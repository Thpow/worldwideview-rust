# Environmental — Spot Elevations

WorldWideView Rust data-source package for `arcgis.25b12c7c4cb9.l1`.

ArcGIS FeatureServer layer 'Spot Elevations' from 'Environmental'. Environmental data for the Atlas viewer.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=25b12c7c4cb940c596a62b9596865372
- Service: https://services1.arcgis.com/j8dqo2DJE7mVUBU1/arcgis/rest/services/Environmental/FeatureServer
- Layer: `Spot Elevations` (`esriGeometryPoint`)
- Owner: `WorcesterGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
