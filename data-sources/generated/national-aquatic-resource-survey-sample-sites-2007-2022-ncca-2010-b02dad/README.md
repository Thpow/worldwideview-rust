# NCCA 2010

WorldWideView Rust data-source package for `arcgis.b02dad6ffadd.l22`.

ArcGIS FeatureServer layer 'NCCA 2010' from 'National Aquatic Resource Survey Sample Sites 2007-2022'. Comprehensive target sampled data representing National Aquatic Resource Survey sample sites across multiple survey years and National Aquatic Resource Surveys across the United States.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b02dad6ffadd4443a5a3a131c750a8dd
- Service: https://services.arcgis.com/cJ9YHowT8TU7DUyn/arcgis/rest/services/All_NARS_Sites_9_16_22b_WFL1/FeatureServer
- Layer: `NCCA 2010` (`esriGeometryPoint`)
- Owner: `KWADE01_EPA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
