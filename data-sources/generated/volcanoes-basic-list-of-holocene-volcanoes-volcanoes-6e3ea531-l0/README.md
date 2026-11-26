# Volcanoes (Basic List of Holocene Volcanoes)

WorldWideView Rust data-source package for `arcgis.6e3ea5315a7f.l0`.

ArcGIS FeatureServer layer 'Volcanoes' from 'Volcanoes (Basic List of Holocene Volcanoes)'. This layer represents volcanoes that have had eruptions during the Holocene period (approximately the last 12,000 years). It is derived from the Smithsonian Institution’s Global Volcanism Program (GVP) database. The dataset contains 1,249 volcanoes with detailed attributes.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6e3ea5315a7f4a36aaa1c4e34d650282
- Service: https://services6.arcgis.com/eMd5K6XXEvJETxfQ/arcgis/rest/services/Volcanoes/FeatureServer
- Layer: `Volcanoes` (`esriGeometryPoint`)
- Owner: `f_avakian`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
