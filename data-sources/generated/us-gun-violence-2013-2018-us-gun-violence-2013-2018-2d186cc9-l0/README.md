# US Gun Violence 2013 2018

WorldWideView Rust data-source package for `arcgis.2d186cc9dbba.l0`.

ArcGIS FeatureServer layer 'US_Gun_Violence_2013_2018' from 'US_Gun_Violence_2013_2018'. This dataset has detailed information on over 260,000 gun violence incidents across the United States from 2013 until 2017.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2d186cc9dbba448782a1723a67873f7d
- Service: https://services7.arcgis.com/mOWOr0bFV6IaaFfb/arcgis/rest/services/US_Gun_Violence_2013_2018/FeatureServer
- Layer: `US_Gun_Violence_2013_2018` (`esriGeometryPoint`)
- Owner: `jhumph13_tnstate`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
