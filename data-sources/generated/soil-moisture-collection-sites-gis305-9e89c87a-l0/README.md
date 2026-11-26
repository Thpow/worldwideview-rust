# Soil Moisture Collection Sites — Gis305

WorldWideView Rust data-source package for `arcgis.9e89c87ae053.l0`.

ArcGIS FeatureServer layer 'GIS305' from 'Soil Moisture Collection Sites'. GIS305 defines the locations where measurements of soil moisture (%volume) are taken on Konza Prairie. These data are to be used in conjunction with the ASM01 (soil moisture) dataset.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9e89c87ae0534429a2bdfc6466c4422c
- Service: https://services.arcgis.com/djZgF6YJCuO8rbmH/arcgis/rest/services/GIS305/FeatureServer
- Layer: `GIS305` (`esriGeometryPoint`)
- Owner: `Perndagern023`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
