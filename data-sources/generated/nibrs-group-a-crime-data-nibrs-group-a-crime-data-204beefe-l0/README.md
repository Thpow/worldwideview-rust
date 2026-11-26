# NIBRS Group A Crime Data: NIBRS Group A Crime Data

WorldWideView Rust data-source package for `arcgis.204beefe92a6.l0`.

ArcGIS FeatureServer layer 'NIBRS Group A Crime Data' from 'NIBRS Group A Crime Data'. This dataset represents the location and characteristics of major (Group A) crime against persons such as homicide, shooting, robbery, aggravated assault etc. within the City of Baltimore. Data is updated weekly. This dataset contains crime data starting 1/1/2022 through present under the National Incident-Based Reporting System (NIBRS). For more i

- ArcGIS item: https://www.arcgis.com/home/item.html?id=204beefe92a645d79fdf0969957bbdf8
- Service: https://services1.arcgis.com/UWYHeuuJISiGmgXx/arcgis/rest/services/NIBRS_GroupA_Crime_Data/FeatureServer
- Layer: `NIBRS Group A Crime Data` (`esriGeometryPoint`)
- Owner: `baltimore_city`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
