# Aral Sea Watershed Dams

WorldWideView Rust data-source package for `arcgis.f8fb09f1b97c.l0`.

ArcGIS FeatureServer layer 'Dams' from 'AralSeaWatershedDams'. Investigation of the areas around the Aral Sea using it's waters for irrigation

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f8fb09f1b97c4be6b52ae51dd9ece3f9
- Service: https://services.arcgis.com/BG6nSlhZSAWtExvp/arcgis/rest/services/AralSeaWatershedDams/FeatureServer
- Layer: `Dams` (`esriGeometryPoint`)
- Owner: `Esri_GeoInquiry_EnvScience`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
