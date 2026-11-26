# Public Facilities and Infrastructure

WorldWideView Rust data-source package for `arcgis.d79938ebb768.l0`.

ArcGIS FeatureServer layer 'Public Facilities and Infrastructure' from 'Public Facilities and Infrastructure'. Public facilities and infrastructure along the Massachusetts coast potentially inundated by sea level rise, located within Federal Emergency Management Agency (FEMA) coastal flood zones, and inundated by hurricane surge.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d79938ebb7684f2ab640677d7e882574
- Service: https://services1.arcgis.com/7iJyYTjCtKsZS1LR/arcgis/rest/services/Critical_Facility_Pts/FeatureServer
- Layer: `Public Facilities and Infrastructure` (`esriGeometryPoint`)
- Owner: `MassCZM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
