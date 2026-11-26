# Stormwater Connect Sump and No Sump: Connect Sump and No Sump

WorldWideView Rust data-source package for `arcgis.c73fd3d8e86b.l0`.

ArcGIS FeatureServer layer 'Connect Sump and No Sump' from 'Stormwater Connect Sump and No Sump'. Sump is a connecting structure designed to interrupt the flow of rainwater and allow for settling and collection of sediment, debris, detritus, contaminants, etc., prior to transfer to the outlet pipe. They have an effective sump greater than 12 inches. No Sump features are connecting structures without an effective sump.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c73fd3d8e86b400aa2285c8728d31684
- Service: https://services.arcgis.com/Ej0PsM5Aw677QF1W/arcgis/rest/services/SW_CONN_SUMP_NOSUMP_POINT_2596/FeatureServer
- Layer: `Connect Sump and No Sump` (`esriGeometryPoint`)
- Owner: `KingCounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
