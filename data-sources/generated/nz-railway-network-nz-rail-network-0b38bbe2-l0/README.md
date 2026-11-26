# NZ Railway Network — NZ Rail Network

WorldWideView Rust data-source package for `arcgis.0b38bbe20d3f.l0`.

ArcGIS FeatureServer layer 'NZ_Rail_Network' from 'NZ Railway Network'. Rail network (track centreline) for all existing rail track in NZ, for generic mapping use.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0b38bbe20d3f4ebdab4e15e90ba3edbc
- Service: https://services6.arcgis.com/eqX2HMCD3H8MUs6Q/arcgis/rest/services/NZ_Rail_Network/FeatureServer
- Layer: `NZ_Rail_Network` (`esriGeometryPolyline`)
- Owner: `gis.support@kiwirail.co.nz`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
