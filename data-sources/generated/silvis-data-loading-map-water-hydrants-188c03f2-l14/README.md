# Silvis Data Loading Map — Water Hydrants

WorldWideView Rust data-source package for `arcgis.188c03f2085a.l14`.

ArcGIS FeatureServer layer 'Water Hydrants' from 'Silvis Data Loading Map'. Use this to load GIS layers to AGO maps and apps

- ArcGIS item: https://www.arcgis.com/home/item.html?id=188c03f2085a44a59b2e666e4488f55b
- Service: https://services6.arcgis.com/iZ6GmQZ9zaRNfvWH/arcgis/rest/services/Silvis_Data_Loading_Map_New_WFL1/FeatureServer
- Layer: `Water Hydrants` (`esriGeometryPoint`)
- Owner: `QCGIS_LisaM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
