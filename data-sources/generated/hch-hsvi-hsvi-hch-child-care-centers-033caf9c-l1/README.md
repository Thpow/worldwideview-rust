# HCH HSVI — HSVI HCH Child Care Centers

WorldWideView Rust data-source package for `arcgis.033caf9cbb05.l1`.

ArcGIS FeatureServer layer 'HSVI_HCH_Child_Care_Centers' from 'HCH_HSVI'. Critical infrastructure affected by the highest critical heat (HCH) scenario (zones above 96°F), and are within the highest social vulnerability (HSVI) zone.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=033caf9cbb05401a9ef164eea51eaf13
- Service: https://services1.arcgis.com/k3vhq11XkBNeeOfM/arcgis/rest/services/HCH_HSVI/FeatureServer
- Layer: `HSVI_HCH_Child_Care_Centers` (`esriGeometryPoint`)
- Owner: `SustainabilityOffice_cor`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
