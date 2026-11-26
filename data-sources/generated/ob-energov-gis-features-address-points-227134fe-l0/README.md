# OB EnerGov GIS features — Address Points

WorldWideView Rust data-source package for `arcgis.227134fef290.l0`.

ArcGIS FeatureServer layer 'Address Points' from 'OB EnerGov GIS_features'. EnerGov - Ormond Beach display map or data map

- ArcGIS item: https://www.arcgis.com/home/item.html?id=227134fef2904e1b9a7bf6e622d0a8bb
- Service: https://services5.arcgis.com/tHety5Dlgpjia0CW/arcgis/rest/services/OB_EnerGov_GIS_Map_WFL1/FeatureServer
- Layer: `Address Points` (`esriGeometryPoint`)
- Owner: `ray.miller_ormondbeach`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
