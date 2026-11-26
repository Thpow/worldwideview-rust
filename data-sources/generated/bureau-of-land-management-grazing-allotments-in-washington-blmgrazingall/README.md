# Bureau of Land Management Grazing Allotments in Washington — BLM Grazing Allotments WA

WorldWideView Rust data-source package for `arcgis.04f65d853793.l0`.

ArcGIS FeatureServer layer 'BLMGrazingAllotments_WA' from 'Bureau of Land Management Grazing Allotments in Washington'. Land use planning, allotment management plans, and analysis.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=04f65d85379348749dc457b1ea643cee
- Service: https://services5.arcgis.com/blOLLDKGIKLkf1Bv/arcgis/rest/services/BLMGrazingAllotments_WA/FeatureServer
- Layer: `BLMGrazingAllotments_WA` (`esriGeometryPolygon`)
- Owner: `rghatfield`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
