# MO 2018 Sinkholes

WorldWideView Rust data-source package for `arcgis.bb7ecb814719.l0`.

ArcGIS FeatureServer layer 'MO_2018_Sinkholes' from 'MO_2018_Sinkholes'. This data set was developed to locate known and probable sinkhole locations within the State of Missouri.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bb7ecb814719469a95151c2db3250397
- Service: https://services2.arcgis.com/kNS2ppBA4rwAQQZy/arcgis/rest/services/MO_2018_Sinkholes/FeatureServer
- Layer: `MO_2018_Sinkholes` (`esriGeometryPoint`)
- Owner: `MSDISMizzou`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
