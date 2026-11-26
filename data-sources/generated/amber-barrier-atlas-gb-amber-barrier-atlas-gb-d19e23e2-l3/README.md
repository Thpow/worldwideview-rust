# AMBER Barrier Atlas (GB)

WorldWideView Rust data-source package for `arcgis.d19e23e2bcfb.l3`.

ArcGIS FeatureServer layer 'AMBER Barrier Atlas (GB)' from 'AMBER Barrier Atlas (GB)'. This is a subset of the European Barrier Atlas generated as part of the EU-funded AMBER project. Barrier data were compiled from existing databases and were ground truthed by field surveys in England, Scotland and Wales.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d19e23e2bcfb4a58b83866ea06fa65f9
- Service: https://services3.arcgis.com/Bb8lfThdhugyc4G3/arcgis/rest/services/AMBER_Barrier_Atlas_GB/FeatureServer
- Layer: `AMBER Barrier Atlas (GB)` (`esriGeometryPoint`)
- Owner: `alfie.kelly@theriverstrust`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
