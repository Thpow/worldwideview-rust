# GDI Soil Moisture

WorldWideView Rust data-source package for `arcgis.99ab470bd69e.l0`.

ArcGIS FeatureServer layer 'GDI_Soil_Moisture' from 'GDI_Soil_Moisture'. GDI south soil moisture taken with General DSMM500 Soil Moisture Meter. All moisture measurements are taken in percentages.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=99ab470bd69e459fb240a052ca74561b
- Service: https://services1.arcgis.com/0EOqWPtpCmgQr2ay/arcgis/rest/services/GDI_Soil_Moisture/FeatureServer
- Layer: `GDI_Soil_Moisture` (`esriGeometryPoint`)
- Owner: `agruber22@COAGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
