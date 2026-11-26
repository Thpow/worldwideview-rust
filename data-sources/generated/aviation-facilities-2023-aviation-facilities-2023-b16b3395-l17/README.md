# Aviation Facilities 2023

WorldWideView Rust data-source package for `arcgis.b16b33958e1c.l17`.

ArcGIS FeatureServer layer 'Aviation Facilities 2023' from 'Aviation Facilities 2023'. This dataset contains point features representing the location of aviation facilities (including airports, heliports, and ultralight facilities) in Indiana. This data was obtained from the NTAD on 11/9/2023 (https://geodata.bts.gov/datasets/usdot::aviation-facilities/about).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b16b33958e1c4bd0bc81c4167d00d307
- Service: https://gisdata.in.gov/server/rest/services/Hosted/Aviation_Facilities_2023/FeatureServer
- Layer: `Aviation Facilities 2023` (`esriGeometryPoint`)
- Owner: `IndianaMap`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
