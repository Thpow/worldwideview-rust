# All Commercial Fishing Regulations

WorldWideView Rust data-source package for `arcgis.2b174402400c.l0`.

ArcGIS FeatureServer layer 'All Commercial Fishing Regulations' from 'Commercial Fishing Regulations'. Commercial Fishing Regulations represent Commercial Fishing prohibitions and restrictions within New Zealand’s Exclusive Economic Zone (EEZ) as per New Zealand Commercial Fishing Regulations legislation for the purpose of Fisheries management.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2b174402400c4bcd9afd2c86ee93efb9
- Service: https://geospatial.mpi.govt.nz/portal/rest/services/MARINE/CommercialFishing/FeatureServer
- Layer: `All Commercial Fishing Regulations` (`esriGeometryPolygon`)
- Owner: `MPIGeospatialManagement`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
