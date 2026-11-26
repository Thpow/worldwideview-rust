# North America Glaciers and Sea Ice — North America Glaciers

WorldWideView Rust data-source package for `arcgis.02ec7be64b51.l1`.

ArcGIS FeatureServer layer 'North America Glaciers' from 'North America Glaciers and Sea Ice'. This North American Environmental Atlas base layer, published in 2011 by the Commission for Environmental Cooperation (CEC), shows areas of permanent ice found on the North American landmass, including Greenland, areas of land found within glaciers, as well as the approximate extent of marine areas in the Arctic covered by permanent polar ice.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=02ec7be64b514609bf8739728542fd6f
- Service: https://services7.arcgis.com/oF9CDB4lUYF7Um9q/arcgis/rest/services/North_American_Glaciers_and_Sea_Ice/FeatureServer
- Layer: `North America Glaciers` (`esriGeometryPolygon`)
- Owner: `CECAtlas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
