# USDA Forest Service Grazing Allotments in Washington — USFS Grazing Allotments WA

WorldWideView Rust data-source package for `arcgis.4118e688a116.l0`.

ArcGIS FeatureServer layer 'USFSGrazingAllotments_WA' from 'USDA Forest Service Grazing Allotments in Washington'. Designates boundaries to establish extent of livestock distribution and management within the allotment. This is a published layer created by combining GIS data managed by each National Forest and attribute data stored in the Forest Service Infra database application. This dataset is designed for reporting and analysis and is not used to enter or e

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4118e688a1164f6387d1ef39dfd264f8
- Service: https://services5.arcgis.com/blOLLDKGIKLkf1Bv/arcgis/rest/services/USFSGrazingAllotments_WA/FeatureServer
- Layer: `USFSGrazingAllotments_WA` (`esriGeometryPolygon`)
- Owner: `rghatfield`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
