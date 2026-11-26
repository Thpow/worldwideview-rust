# NZ Police Station Locations (Prototype) — NZ Police Station Locations

WorldWideView Rust data-source package for `arcgis.e052b3d8b49e.l0`.

ArcGIS FeatureServer layer 'NZ Police Station Locations' from 'NZ Police Station Locations (Prototype)'. NZ Police Base Data: Station Locations from https://www.police.govt.nz/contact-us/stations This layer has been created as a temporary source on ArcGIS Online until a more authoritative source from New Zealand Police is available. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e052b3d8b49e4760a625eedbd11fc9e8
- Service: https://services.arcgis.com/XTtANUDT8Va4DLwI/arcgis/rest/services/NZ_Police_Station_Locations/FeatureServer
- Layer: `NZ Police Station Locations` (`esriGeometryPoint`)
- Owner: `nzemgeo`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
