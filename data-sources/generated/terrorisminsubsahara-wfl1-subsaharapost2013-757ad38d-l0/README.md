# Terrorism IN Sub Sahara — Sub Sahara Post2013

WorldWideView Rust data-source package for `arcgis.757ad38db11a.l0`.

ArcGIS FeatureServer layer 'SubSaharaPost2013' from 'TerrorismINSubSahara_WFL1'. This map shows the terrorism events that occured in sub saharan Africa from 2013 to 2016. Data was compiled from the University of Maryland's Global Terrorism Database. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=757ad38db11a4eeb86b9de6f831f2d6a
- Service: https://services1.arcgis.com/Ezk9fcjSUkeadg6u/arcgis/rest/services/TerrorismINSubSahara_WFL1/FeatureServer
- Layer: `SubSaharaPost2013` (`esriGeometryPoint`)
- Owner: `aruff_uagis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
