# Upper Sacramento River CDEC Station Data — CDEC Stations

WorldWideView Rust data-source package for `arcgis.a0cd7ebdbfb7.l0`.

ArcGIS FeatureServer layer 'CDEC_Stations' from 'Upper Sacramento River CDEC Station Data'.  Data is harvested from CDEC to provide the most updated information possible. This layer was created for use in the Red Bluff Field Office daily operations dashboard to inform personnel and collaborating agencies of environmental conditions.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a0cd7ebdbfb74cba9d708106a0253417
- Service: https://services.arcgis.com/kpMKjjLr8H1rZ4XO/arcgis/rest/services/Upper_Sacramento_River_CDEC_Station_Data/FeatureServer
- Layer: `CDEC_Stations` (`esriGeometryPoint`)
- Owner: `RBFO_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
