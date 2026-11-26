# MassDEP Eelgrass Mapping Project (Feature Service)

WorldWideView Rust data-source package for `arcgis.06aaf0fdd9f5.l5`.

ArcGIS FeatureServer layer 'Phase 6:  2019-2023' from 'MassDEP Eelgrass Mapping Project (Feature Service)'. These layers depict eelgrass beds mapped by the MassDEP Eelgrass Mapping Project. Seagrass beds are critical wetlands components of shallow marine ecosystems along the Massachusetts coastline. Feature service from MassGIS.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=06aaf0fdd9f54a11b815a169fde88989
- Service: https://arcgisserver.digital.mass.gov/arcgisserver/rest/services/AGOL/MassDepEelgrassMappingProject/FeatureServer
- Layer: `Phase 6:  2019-2023` (`esriGeometryPolygon`)
- Owner: `MassGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
