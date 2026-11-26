# Waste Water Treatment Plant — WWTPCap

WorldWideView Rust data-source package for `arcgis.802210099fab.l0`.

ArcGIS FeatureServer layer 'WWTPCap' from 'WasteWaterTreatmentPlant'. Data was compiled for approximate spatial data regarding water treatment facilities within Arizona.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=802210099fab4af7ba9373fa708c096c
- Service: https://services3.arcgis.com/0OPQIK59PJJqLK0A/arcgis/rest/services/WasteWaterTreatmentPlant/FeatureServer
- Layer: `WWTPCap` (`esriGeometryPoint`)
- Owner: `KylCenter`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
