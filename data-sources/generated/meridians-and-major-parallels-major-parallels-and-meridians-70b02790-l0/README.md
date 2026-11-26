# Meridians and Major Parallels — Major Parallels and Meridians

WorldWideView Rust data-source package for `arcgis.70b02790add9.l0`.

ArcGIS FeatureServer layer 'Major Parallels and Meridians' from 'Meridians and Major Parallels'. Lines such as the prime meridian and equator help us describe our location on the earth and patterns we see globally.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=70b02790add94ce990ead498d974e3c9
- Service: https://services.arcgis.com/As5CFN3ThbQpy8Ph/arcgis/rest/services/LongitudesAndLatitudes/FeatureServer
- Layer: `Major Parallels and Meridians` (`esriGeometryPolyline`)
- Owner: `mm.atlas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
