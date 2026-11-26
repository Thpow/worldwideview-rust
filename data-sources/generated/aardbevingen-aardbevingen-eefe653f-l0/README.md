# Aardbevingen

WorldWideView Rust data-source package for `arcgis.eefe653f349e.l0`.

ArcGIS FeatureServer layer 'Aardbevingen' from 'Aardbevingen'. In deze kaartlaag zijn de aardbevingen uit de aardbevings-catalogus van Nederland te vinden. Hierin staan zowel tectonische als geïnduceerde aardbevingen. De data wordt elk uur geactualiseerd en is afkomstig van het KNMI.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=eefe653f349e47b48a380533a839b7fb
- Service: https://services.arcgis.com/nSZVuSZjHpEZZbRo/arcgis/rest/services/Aardbevingen/FeatureServer
- Layer: `Aardbevingen` (`esriGeometryPoint`)
- Owner: `Esri_NL_Content`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
