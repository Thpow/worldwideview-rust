# VA Settlements VGA — Jamestown

WorldWideView Rust data-source package for `arcgis.3e73a943c2bb.l0`.

ArcGIS FeatureServer layer 'Jamestown' from 'VA_Settlements_VGA'. Historical map service showing English settlement patterns in Virginia in 1634, including settlements, churches, rivers, Jamestown, and colonial boundaries.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3e73a943c2bb4480931d570c74699936
- Service: https://services1.arcgis.com/TQSFiGYN0xveoERF/arcgis/rest/services/VA_Settlements_VGA/FeatureServer
- Layer: `Jamestown` (`esriGeometryPoint`)
- Owner: `vageoinquiries`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
