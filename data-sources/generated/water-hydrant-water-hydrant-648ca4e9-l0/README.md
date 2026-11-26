# Water Hydrant: Water Hydrant

WorldWideView Rust data-source package for `arcgis.648ca4e9c98f.l0`.

ArcGIS FeatureServer layer 'Water Hydrant' from 'Water Hydrant'. This dataset shows true location of City-owned water hydrants in City of Calgary. The hydrant location is at the end of a hydrant lead connected to water pipe.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=648ca4e9c98f453b912547c8409bb1fe
- Service: https://services1.arcgis.com/AVP60cs0Q9PEA8rH/arcgis/rest/services/Water_Hydrant/FeatureServer
- Layer: `Water Hydrant` (`esriGeometryPoint`)
- Owner: `calgary.ca`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
