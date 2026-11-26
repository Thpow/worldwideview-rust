# Airspace NOTAMs — survey

WorldWideView Rust data-source package for `arcgis.bec04a6491a7.l0`.

ArcGIS FeatureServer layer 'survey' from 'Airspace_NOTAMs'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bec04a6491a7448ebadfe51e6ff16e07
- Service: https://services5.arcgis.com/62o2qANhRqripAuB/arcgis/rest/services/survey123_8d9e7cfb74cd4aa58fdf5296efb3efd1/FeatureServer
- Layer: `survey` (`esriGeometryPoint`)
- Owner: `jweaver_AviationCharting`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
