# LRD Renewables — Wind Turbines

WorldWideView Rust data-source package for `arcgis.2370ac046186.l0`.

ArcGIS FeatureServer layer 'Wind_Turbines' from 'LRD_Renewables'. LRD FOI Renewables

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2370ac04618649159ff15dea2b9b57cd
- Service: https://services-ap1.arcgis.com/vh59f3ZyAEAhnejO/arcgis/rest/services/LRD_Renewables/FeatureServer
- Layer: `Wind_Turbines` (`esriGeometryMultipoint`)
- Owner: `hutcheon@cfa.vic.gov.au_viccfa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
