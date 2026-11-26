# Hawaii ESI 2001 — anchialine pool

WorldWideView Rust data-source package for `arcgis.6f9b8ca9922c.l0`.

ArcGIS FeatureServer layer 'anchialine pool' from 'Hawaii ESI 2001'. Environmental Sensitivity Index (ESI) data characterize the marine and coastal environments and wildlife based on sensitivity to spilled oil.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6f9b8ca9922c499699864687bfd03872
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/Hawaii_ESI_2001_test/FeatureServer
- Layer: `anchialine pool` (`esriGeometryPoint`)
- Owner: `zachary.whelan_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
