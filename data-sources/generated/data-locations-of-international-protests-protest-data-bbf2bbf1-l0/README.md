# Data - Locations of International Protests — protest data

WorldWideView Rust data-source package for `arcgis.bbf2bbf13bea.l0`.

ArcGIS FeatureServer layer 'protest_data' from 'Data - Locations of International Protests'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bbf2bbf13bea44c49c650369fd51b06c
- Service: https://services6.arcgis.com/5aTZOBLHgY2JnmmE/arcgis/rest/services/protest_data/FeatureServer
- Layer: `protest_data` (`esriGeometryPoint`)
- Owner: `sara@stolaf.edu_stolaf`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
