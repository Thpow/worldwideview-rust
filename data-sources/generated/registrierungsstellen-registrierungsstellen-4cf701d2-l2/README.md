# Registrierungsstellen

WorldWideView Rust data-source package for `arcgis.4cf701d22b03.l2`.

ArcGIS FeatureServer layer 'Registrierungsstellen' from 'Registrierungsstellen'. Daten der Registrierungsstellen für geflüchtete Menschen im Zuge der Fluchtbewegungen durch den Ukraine-Konflikt.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4cf701d22b034603bf041d97a066dff1
- Service: https://services2.arcgis.com/38XVhlZhm1ZnNNqw/arcgis/rest/services/Registrierungsstellen/FeatureServer
- Layer: `Registrierungsstellen` (`esriGeometryPoint`)
- Owner: `Bundesministerium.Inneres`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
