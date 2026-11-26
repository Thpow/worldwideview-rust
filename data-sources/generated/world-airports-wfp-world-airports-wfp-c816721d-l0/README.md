# World Airports (WFP)

WorldWideView Rust data-source package for `arcgis.c816721d8a51.l0`.

ArcGIS FeatureServer layer 'World_Airports_(WFP)' from 'World Airports (WFP)'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c816721d8a514dce91de1e1424964f81
- Service: https://services.arcgis.com/5T5nSi527N4F7luB/arcgis/rest/services/World_Airports_(WFP)/FeatureServer
- Layer: `World_Airports_(WFP)` (`esriGeometryPoint`)
- Owner: `er_admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
