# PGC Infrastructure — Parking Area

WorldWideView Rust data-source package for `arcgis.0190ee8d699a.l100`.

ArcGIS FeatureServer layer 'Parking Area' from 'PGC Infrastructure'. Regional Headquarters, Visitor Centers, Parking Areas, Signs, Gates, and Boat Launches on State Game Lands.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0190ee8d699a4da080c6c0ad62d049c9
- Service: https://services1.arcgis.com/k8yxvICm95iIFicb/arcgis/rest/services/PGC_Infrastructure/FeatureServer
- Layer: `Parking Area` (`esriGeometryPoint`)
- Owner: `PAGameCommissionGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
