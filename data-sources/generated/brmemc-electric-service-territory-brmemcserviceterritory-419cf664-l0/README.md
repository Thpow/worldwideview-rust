# Brmemc Electric Service Territory — Brmemc Service Territory

WorldWideView Rust data-source package for `arcgis.419cf664610b.l0`.

ArcGIS FeatureServer layer 'BRMEMCServiceTerritory' from 'BRMEMC Electric Service Territory'. The Service Territory of Blue Ridge Mountain EMC. This boundary, in Georgia, is defined by documents filed with the Georgia Public Service Commission under the 1977 Georgia Territorial Electric Service Act (O.C.G.A. § 46-3-1).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=419cf664610b4a21b7a15f6bb69b86aa
- Service: https://services3.arcgis.com/hMAx8ICMET6TGbuB/arcgis/rest/services/BRMEMC_Service_Territory/FeatureServer
- Layer: `BRMEMCServiceTerritory` (`esriGeometryPolygon`)
- Owner: `dfrizzell`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
