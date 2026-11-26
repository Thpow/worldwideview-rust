# Marine — Piers

WorldWideView Rust data-source package for `arcgis.d6d5b91347ba.l0`.

ArcGIS FeatureServer layer 'Piers' from 'Marine'. Location of Lighthouses, Piers, Navigation Beacons and Lighted Buoys. Donegal has numerous Lighthouses, Piers, Navigation Beacons and Lighted Buoys around the coast.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d6d5b91347ba43118249ac7141180585
- Service: https://services2.arcgis.com/WRtfelnPg3R7bCEW/arcgis/rest/services/Marine/FeatureServer
- Layer: `Piers` (`esriGeometryPoint`)
- Owner: `DonegalGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
