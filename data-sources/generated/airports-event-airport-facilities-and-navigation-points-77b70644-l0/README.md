# airports event — Airport Facilities and Navigation Points

WorldWideView Rust data-source package for `arcgis.77b7064427c7.l0`.

ArcGIS FeatureServer layer 'Airport Facilities and Navigation Points' from 'airports_event'. Tema: Negocios y Gestión Idioma: Inglés Organización: Equipo Humanitario de OpenStreetMap (HOT) Fuente: Humanitarian Data Exchange (HDX) Simulado/Real: Real Enlace original: https://data.humdata.org/dataset/hotosm_mex_airports Transformación: La capa se cruzó geográficamente con el mapa simplificado de municipios para incluir el municipio asociado.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=77b7064427c747738150e19838a4341e
- Service: https://services2.arcgis.com/cPVqgcKAQtE6xCja/arcgis/rest/services/airports_event/FeatureServer
- Layer: `Airport Facilities and Navigation Points` (`esriGeometryPoint`)
- Owner: `ALopez-Carr_DirectR`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
