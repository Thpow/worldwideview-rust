# NC PublicWifi pts 2020 — NC PublicWifi Pts Schools

WorldWideView Rust data-source package for `arcgis.89485adf7eb2.l0`.

ArcGIS FeatureServer layer 'NC_PublicWifi_Pts_Schools' from 'NC_PublicWifi_pts_2020'. Public Wi-Fi spots in North Carolina by provider. These Wi-Fi spots are being mapped in response to COVID-19 as providers make available points of access for students.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=89485adf7eb2493295d22eaf0c44f9df
- Service: https://services5.arcgis.com/mSDBiLWaIfH92NqI/arcgis/rest/services/NC_PublicWifi_pts_2020/FeatureServer
- Layer: `NC_PublicWifi_Pts_Schools` (`esriGeometryPoint`)
- Owner: `bdshelton`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
