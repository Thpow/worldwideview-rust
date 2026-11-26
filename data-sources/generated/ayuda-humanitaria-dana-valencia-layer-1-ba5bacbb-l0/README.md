# Ayuda Humanitaria DANA Valencia — Layer 1

WorldWideView Rust data-source package for `arcgis.ba5bacbbe520.l0`.

ArcGIS FeatureServer layer 'Layer_1' from 'Ayuda Humanitaria DANA Valencia'. The following map uses the Homa Reto methodology to generate an overview of resources in Madrid, Barcelona, Valencia, and surrounding areas to mobilize civil society for a swift humanitarian response.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ba5bacbbe520486caa9996eb3af4be86
- Service: https://services8.arcgis.com/hbgVm405gIymZdv8/arcgis/rest/services/Ayuda_Humanitaria_DANA_Valencia/FeatureServer
- Layer: `Layer_1` (`esriGeometryPoint`)
- Owner: `Elaine_Donderer`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
