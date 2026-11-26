# Wyco Lakes Ponds

WorldWideView Rust data-source package for `arcgis.36961908e137.l0`.

ArcGIS FeatureServer layer 'Wyco_Lakes_Ponds' from 'Wyco_Lakes_Ponds'. The NHD is a national framework for assigning reach addresses to water-related entities, such as industrial discharges, drinking water supplies, fish habitat areas, wild and scenic rivers. Reach addresses establish the locations of these entities relative to one another within the NHD surface water drainage network, much like addresses on streets. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=36961908e1374d5bb30b5038aedf91d4
- Service: https://services3.arcgis.com/Sq7KUOgahdDkqoAp/arcgis/rest/services/Wyco_Lakes_Ponds/FeatureServer
- Layer: `Wyco_Lakes_Ponds` (`esriGeometryPolygon`)
- Owner: `jcraigmile_wyco`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
