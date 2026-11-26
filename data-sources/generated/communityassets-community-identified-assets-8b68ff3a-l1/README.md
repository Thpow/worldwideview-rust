# Community Assets — Community Identified Assets

WorldWideView Rust data-source package for `arcgis.8b68ff3ac424.l1`.

ArcGIS FeatureServer layer 'Community Identified Assets' from 'CommunityAssets'. Feature Service showing neighborhoods, incorporated cities, places , towns and their council districts

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8b68ff3ac4244737892014deeedc9e09
- Service: https://services3.arcgis.com/3BNR7G2l3e5kzsAF/arcgis/rest/services/CommunityAssets/FeatureServer
- Layer: `Community Identified Assets` (`esriGeometryPoint`)
- Owner: `cfngeo`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
