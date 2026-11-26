# Volcanoes Global — Volcanoes (Dscott0)

WorldWideView Rust data-source package for `arcgis.954ac642ed29.l0`.

ArcGIS FeatureServer layer 'Volcanoes' from 'Volcanoes Global'. Global volcanoes based on data originally from the volcano download list located at the Smithsonian's 'This Dynamic Planet' site in the downloads section. Others at TERC have added the type from some source and this author has simplified this list.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=954ac642ed294c5386b4bc78f31d3dc6
- Service: https://services.arcgis.com/BG6nSlhZSAWtExvp/arcgis/rest/services/VolcanoesGlobal/FeatureServer
- Layer: `Volcanoes` (`esriGeometryPoint`)
- Owner: `Dscott0`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
