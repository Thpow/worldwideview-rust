# Tunnels (brian.hall@parks.wa.gov wa stateparks)

WorldWideView Rust data-source package for `arcgis.e972792455a7.l0`.

ArcGIS FeatureServer layer 'Tunnels' from 'Tunnels'. location of tunnels occurring along Washington State Park Trails

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e972792455a742af9b8d4be14b815258
- Service: https://services5.arcgis.com/4LKAHwqnBooVDUlX/arcgis/rest/services/Tunnels/FeatureServer
- Layer: `Tunnels` (`esriGeometryPoint`)
- Owner: `brian.hall@parks.wa.gov_wa_stateparks`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
