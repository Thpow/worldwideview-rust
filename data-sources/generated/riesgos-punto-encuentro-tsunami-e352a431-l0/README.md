# Riesgos — Punto Encuentro Tsunami

WorldWideView Rust data-source package for `arcgis.e352a431e70a.l0`.

ArcGIS FeatureServer layer 'Punto_Encuentro_Tsunami' from 'Riesgos'. Zonas de riesgo, vías de evacuación y puntos de encuentro en caso de Tsunami de la ciudad de Punta Arenas, descargadas desde el Visor web Chile Preparado de la ONEMI

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e352a431e70a4d47a12e59ba145f5bb6
- Service: https://services6.arcgis.com/7he6XdQyT8BzSLMa/arcgis/rest/services/Riesgos/FeatureServer
- Layer: `Punto_Encuentro_Tsunami` (`esriGeometryPoint`)
- Owner: `bimsurarquitectos`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
