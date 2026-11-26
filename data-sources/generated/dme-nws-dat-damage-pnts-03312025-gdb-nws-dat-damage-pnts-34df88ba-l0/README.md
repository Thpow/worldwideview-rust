# nws dat damage pnts (FTLA wookim2)

WorldWideView Rust data-source package for `arcgis.34df88ba3aa8.l0`.

ArcGIS FeatureServer layer 'nws_dat_damage_pnts' from 'DME_nws_dat_damage_pnts_03312025_gdb'. National Weather Service Damage Assessment Toolkit (DAT). Data on this interface is collected during NWS Post-Event Damage Assessments.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=34df88ba3aa848d38a87fd956d040926
- Service: https://services3.arcgis.com/argVNV76waOzEUCP/arcgis/rest/services/DME_nws_dat_damage_pnts_03312025_gdb/FeatureServer
- Layer: `nws_dat_damage_pnts` (`esriGeometryPoint`)
- Owner: `FTLA_wookim2`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
