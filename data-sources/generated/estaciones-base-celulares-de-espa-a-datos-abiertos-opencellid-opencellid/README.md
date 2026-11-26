# Estaciones Base Celulares de España (Datos abiertos OpencellId)

WorldWideView Rust data-source package for `arcgis.31a87916c907.l0`.

ArcGIS FeatureServer layer 'OpenCellID' from 'Estaciones Base Celulares de España (Datos abiertos OpencellId)'. Base de datos de estaciones base celulares de España, que proporciona herramientas esenciales para el seguimiento de dispositivos, análisis de cobertura de red y otros usos comerciales y privados.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=31a87916c9074464b205ad125034022c
- Service: https://services1.arcgis.com/nCKYwcSONQTkPA4K/arcgis/rest/services/OpenCellID/FeatureServer
- Layer: `OpenCellID` (`esriGeometryPoint`)
- Owner: `EsriEspanaContenidos`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
