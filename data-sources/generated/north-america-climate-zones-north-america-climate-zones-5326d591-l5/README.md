# North America Climate Zones

WorldWideView Rust data-source package for `arcgis.5326d5918eb5.l5`.

ArcGIS FeatureServer layer 'North America Climate Zones' from 'North America Climate Zones'. Distribution of climate types across Canada, Mexico, and the United States based on the Köppen-Geiger climate classification. Prepared by the Commission for Environmental Cooperation (CEC) based on the global climate zones presented by Beck et al. (2018). This map represents the spatial distribution in vector format of 29 climate zones (out of 30 g

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5326d5918eb54533818de825d5ed5e3a
- Service: https://services7.arcgis.com/oF9CDB4lUYF7Um9q/arcgis/rest/services/NA_Climate_Zones/FeatureServer
- Layer: `North America Climate Zones` (`esriGeometryPolygon`)
- Owner: `CECAtlas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
