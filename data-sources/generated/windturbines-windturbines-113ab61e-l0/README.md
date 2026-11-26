# Windturbines (Esri NL Content)

WorldWideView Rust data-source package for `arcgis.113ab61ef034.l0`.

ArcGIS FeatureServer layer 'Windturbines' from 'Windturbines'. Deze kaartlaag toont de actuele locatie, ashoogte, rotordiameter en het vermogen van de windturbines in Nederland. De bronhouder is Atlas Leefomgeving.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=113ab61ef0344c14a4911cb76339c47e
- Service: https://services.arcgis.com/nSZVuSZjHpEZZbRo/arcgis/rest/services/Windturbines/FeatureServer
- Layer: `Windturbines` (`esriGeometryPoint`)
- Owner: `Esri_NL_Content`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
