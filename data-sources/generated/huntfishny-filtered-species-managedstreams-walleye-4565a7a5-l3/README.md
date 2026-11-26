# HuntFishNY Filtered Species — Managed Streams Walleye

WorldWideView Rust data-source package for `arcgis.4565a7a53c8c.l3`.

ArcGIS FeatureServer layer 'ManagedStreams Walleye' from 'HuntFishNY_Filtered_Species'. Species-filtered subsets derived from HuntFishNY_Map_Data, powering the species filter in the HuntFish NY apps. Layer names must keep their spaces — the apps parse them.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4565a7a53c8c496cb345c82cde5a9b94
- Service: https://services8.arcgis.com/Gm8ErzzGAy0cDiBa/arcgis/rest/services/HuntFishNY_Filtered_Species/FeatureServer
- Layer: `ManagedStreams Walleye` (`esriGeometryPolyline`)
- Owner: `bicko_gdi`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
