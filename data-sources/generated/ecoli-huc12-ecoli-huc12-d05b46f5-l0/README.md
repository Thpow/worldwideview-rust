# Ecoli HUC12

WorldWideView Rust data-source package for `arcgis.d05b46f5c0d9.l0`.

ArcGIS FeatureServer layer 'Ecoli_HUC12' from 'Ecoli_HUC12'. Ecoli calculations at the HUC 12 watershed level for pets, livestock, wildlife, septic tanks, and wastewater treatment plants.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d05b46f5c0d947889fde2a2f30285bbc
- Service: https://services1.arcgis.com/5Gtv38l8677OspKm/arcgis/rest/services/Ecoli_HUC12/FeatureServer
- Layer: `Ecoli_HUC12` (`esriGeometryPolygon`)
- Owner: `peshoffmt`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
