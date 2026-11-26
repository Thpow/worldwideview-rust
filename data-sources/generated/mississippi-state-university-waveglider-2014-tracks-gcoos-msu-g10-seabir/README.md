# Mississippi State University Waveglider 2014 Tracks (GCOOS) — MSU G10 Seabird 2014

WorldWideView Rust data-source package for `arcgis.cbe10042f227.l0`.

ArcGIS FeatureServer layer 'MSU_G10_Seabird_2014' from 'Mississippi State University Waveglider 2014 Tracks (GCOOS)'. A waveglider will be deployed in the Gulf of Mexico off the west coast of Florida; another off the Louisiana coast; and the third one near the Florida Keys.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cbe10042f2274acda3093262d0696acb
- Service: https://services1.arcgis.com/qr14biwnHA6Vis6l/arcgis/rest/services/Waveglider_MSU_2014/FeatureServer
- Layer: `MSU_G10_Seabird_2014` (`esriGeometryPoint`)
- Owner: `pallavi.tummeti@tamu.edu_tamu`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
