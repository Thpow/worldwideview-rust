# Pilot Reduced Workload Corridors 2 — Airport's

WorldWideView Rust data-source package for `arcgis.85bd144149f8.l0`.

ArcGIS FeatureServer layer 'Airport's' from 'Pilot Reduced Workload Corridors 2_WFL1'. Corridors to avoid congested and dangerous airspace while navigating San Diego airspace. Specifically designed to help new pilot's prevent hazardous encounters.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=85bd144149f8422fa7177b36e487dbd1
- Service: https://services1.arcgis.com/SIYkiqjmENweC50g/arcgis/rest/services/Pilot_Reduced_Workload_Corridors_2_WFL1/FeatureServer
- Layer: `Airport's` (`esriGeometryPolygon`)
- Owner: `dbarragan0493_SDSUGeo`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
