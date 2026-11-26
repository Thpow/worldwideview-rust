# Global list of volcanoes (Smithsonian) — Global list of volcanoes

WorldWideView Rust data-source package for `arcgis.ccf7ba12be3c.l0`.

ArcGIS FeatureServer layer 'Global_list_of_volcanoes' from 'Global list of volcanoes (Smithsonian)'. These files (linked at left) contain basic geographic and geologic information for volcanoes thought to have been active in the last 10,000 years (Holocene).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ccf7ba12be3c437e955d351ef3af8554
- Service: https://services.arcgis.com/DO4gTjwJVIJ7O9Ca/arcgis/rest/services/Global_list_of_volcanoes/FeatureServer
- Layer: `Global_list_of_volcanoes` (`esriGeometryPoint`)
- Owner: `archiveDRP`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
