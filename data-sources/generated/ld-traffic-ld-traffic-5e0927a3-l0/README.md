# LD Traffic

WorldWideView Rust data-source package for `arcgis.5e0927a35ac3.l0`.

ArcGIS FeatureServer layer 'LD_Traffic' from 'LD_Traffic'. The Navigation Data Center (NDC) provides information on locks through the Lock Performance Monitoring System (LPMS), which is a web-based system used to collect and report data on vessels that traverse through Corps-owned or operated locks in near real-time. The primary purpose of the LPMS is to capture data relating to operations of locks, which 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5e0927a35ac34b11a56c1fdcae0568ad
- Service: https://services1.arcgis.com/1AlElnGrgBM62OSj/arcgis/rest/services/LD_Traffic/FeatureServer
- Layer: `LD_Traffic` (`esriGeometryPoint`)
- Owner: `mklopoto_ohiodot`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
