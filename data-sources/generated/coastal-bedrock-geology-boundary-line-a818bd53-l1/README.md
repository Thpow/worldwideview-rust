# Coastal Bedrock Geology — Boundary Line

WorldWideView Rust data-source package for `arcgis.a818bd537d85.l1`.

ArcGIS FeatureServer layer 'Boundary Line' from 'Coastal Bedrock Geology'. A Northern Ireland wide coastal geological dataset, detailing the bedrock geology.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a818bd537d854296851186fcb1df2090
- Service: https://services-eu1.arcgis.com/kswen6BYexuc1SUk/arcgis/rest/services/Bedrock_Geology/FeatureServer
- Layer: `Boundary Line` (`esriGeometryPolyline`)
- Owner: `DAERA_OpenContent`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
