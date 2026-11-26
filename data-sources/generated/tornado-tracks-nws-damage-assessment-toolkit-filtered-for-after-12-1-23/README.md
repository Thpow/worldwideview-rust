# Damage

WorldWideView Rust data-source package for `arcgis.4609f822f159.l0`.

ArcGIS FeatureServer layer 'Damage Points SDE' from 'Tornado Tracks (NWS Damage Assessment Toolkit, filtered for after 12/1/23) - 164fe - Damage Polygons SDE - copy'. This is a feature layer for the NWS Damage Assessment Toolkit. The National Weather Service (NWS) Damage Assessment Toolkit (DAT) has been utilized experimentally to assess damage following tornadoes.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4609f822f1594943a05bc981fa264bbf
- Service: https://services.dat.noaa.gov/arcgis/rest/services/nws_damageassessmenttoolkit/DamageViewer/FeatureServer
- Layer: `Damage Points SDE` (`esriGeometryPoint`)
- Owner: `daniel.rydl`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
