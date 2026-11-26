# Light Rail Routes: Light_Rail_Routes

WorldWideView Rust data-source package for `arcgis.bfa688552e9d.l0`.

ArcGIS FeatureServer layer 'Light_Rail_Routes' from 'Light Rail Routes'. Light rail routes in Sacramento region as of January 2018

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bfa688552e9d4d5abc0ccf40fd40a4ed
- Service: https://services6.arcgis.com/YBp5dUuxCMd8W1EI/arcgis/rest/services/Light_Rail_Routes/FeatureServer
- Layer: `Light_Rail_Routes` (`esriGeometryPolyline`)
- Owner: `SACOG_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
