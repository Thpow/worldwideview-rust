# Shelter In Place (Public View) — Shelter In Place

WorldWideView Rust data-source package for `arcgis.84f41df98a7d.l0`.

ArcGIS FeatureServer layer 'Shelter In Place' from 'Shelter In Place (Public View)'. Provides detailed data on shelter-in-place areas, their status, incidents, and public messages to aid emergency response and planning.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=84f41df98a7d4152bf6c608b50e12c30
- Service: https://services1.arcgis.com/UQRxibT91qYLnH5x/arcgis/rest/services/Shelter_In_Place_(Public_View)/FeatureServer
- Layer: `Shelter In Place` (`esriGeometryPolygon`)
- Owner: `RDCO_EOC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
