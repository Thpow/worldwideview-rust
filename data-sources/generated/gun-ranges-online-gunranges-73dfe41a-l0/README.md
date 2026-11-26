# Gun Ranges Online — GunRanges

WorldWideView Rust data-source package for `arcgis.73dfe41aca7f.l0`.

ArcGIS FeatureServer layer 'GunRanges' from 'Gun_Ranges_Online'. Online map of shooting ranges in Maine

- ArcGIS item: https://www.arcgis.com/home/item.html?id=73dfe41aca7f4c248edc498a3ff71cd7
- Service: https://services1.arcgis.com/RbMX0mRVOFNTdLzd/arcgis/rest/services/Gun_Ranges_Online/FeatureServer
- Layer: `GunRanges` (`esriGeometryPoint`)
- Owner: `Jason.Czapiga@maine.gov_maine`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
