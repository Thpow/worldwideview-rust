# Michigan Orphan Wells — OGMD Orphaned Wells

WorldWideView Rust data-source package for `arcgis.359eff2fb8ee.l0`.

ArcGIS FeatureServer layer 'OGMDOrphanedWells' from 'Michigan Orphan Wells'. Orphaned oil & gas wells in Michigan that will be properly abandoned by the Orphan Well Program using Infrastructure Investment and Jobs Act (IIJA) funds.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=359eff2fb8ee49528969bce36c731d55
- Service: https://utility.arcgis.com/usrsvcs/servers/359eff2fb8ee49528969bce36c731d55/rest/services/EGLE/OGMDOrphanedWells/FeatureServer
- Layer: `OGMDOrphanedWells` (`esriGeometryPoint`)
- Owner: `EgleAdmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
