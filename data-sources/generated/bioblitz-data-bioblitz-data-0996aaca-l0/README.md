# Bioblitz Data

WorldWideView Rust data-source package for `arcgis.0996aaca7945.l0`.

ArcGIS FeatureServer layer 'BIOBLITZ_DATA' from 'Bioblitz Data'. BCPS grade 5 Bioblitz data collection 2018-2019

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0996aaca7945448782b5adc3b8ae0568
- Service: https://services1.arcgis.com/V388bo78v0PokOBx/arcgis/rest/services/BioBlitzV4/FeatureServer
- Layer: `BIOBLITZ_DATA` (`esriGeometryPoint`)
- Owner: `MDgeoED`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
