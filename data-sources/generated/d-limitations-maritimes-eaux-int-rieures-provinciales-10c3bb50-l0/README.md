# Délimitations maritimes — Eaux intérieures provinciales

WorldWideView Rust data-source package for `arcgis.10c3bb50f733.l0`.

ArcGIS FeatureServer layer 'Eaux intérieures provinciales' from 'Délimitations maritimes'. Compilations des limites les plus usuelles des espaces maritimes de la Nouvelle-Calédonie issue du SHOM et la BDADMIN-NC de la DITTT.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=10c3bb50f73348ba820344f41e8609b2
- Service: https://services1.arcgis.com/TZcrgU6CIbqWt9Qv/arcgis/rest/services/Limites_administratives_maritimes/FeatureServer
- Layer: `Eaux intérieures provinciales` (`esriGeometryPolygon`)
- Owner: `explo_carto`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
