# NER — Sewage water treatment plants within district heating areas

WorldWideView Rust data-source package for `arcgis.31dd15fcecbe.l2`.

ArcGIS FeatureServer layer 'Estonia: Sewage water treatment plants within district heating areas' from 'NER'. Overview of existing district heating areas, potential industrial excess heat sources and natural low-temperature heat sources for large-scale heat pumps to provide district heating in the Baltic.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=31dd15fcecbe474592ef4efe6d66a308
- Service: https://services3.arcgis.com/JRDYwqPPUAnbbdBO/arcgis/rest/services/NER/FeatureServer
- Layer: `Estonia: Sewage water treatment plants within district heating areas` (`esriGeometryPoint`)
- Owner: `krkirx@taltech.ee_ttugis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
